use crate::adresse;
use crate::erreurs::{Erreur, Resultat};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};
use url::Url;

const SCHEMA: &str = "
CREATE TABLE favoris (
  id INTEGER PRIMARY KEY,
  parent INTEGER REFERENCES favoris(id) ON DELETE CASCADE,
  titre TEXT NOT NULL,
  url TEXT
);
CREATE INDEX favoris_parent ON favoris(parent);
CREATE TABLE visites (
  url TEXT PRIMARY KEY,
  titre TEXT NOT NULL DEFAULT '',
  nombre INTEGER NOT NULL DEFAULT 1,
  derniere INTEGER NOT NULL
) WITHOUT ROWID;
CREATE INDEX visites_derniere ON visites(derniere DESC);
PRAGMA user_version = 1;
";

// [DON-01]
pub struct Donnees(Mutex<Connection>);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Favori {
    pub id: i64,
    pub parent: Option<i64>,
    pub titre: String,
    pub url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Visite {
    pub url: String,
    pub titre: String,
    pub nombre: i64,
    pub derniere: i64,
}

// [DON-02]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Noeud {
    Page { titre: String, url: String },
    Dossier { titre: String, contenu: Vec<Noeud> },
}

fn court(texte: &str) -> String {
    texte.trim().chars().take(300).collect()
}

fn retenue(url: &str) -> bool {
    url.len() <= 8192
        && Url::parse(url)
            .is_ok_and(|u| matches!(u.scheme(), "http" | "https") && adresse::permise(&u))
}

impl Donnees {
    // [DON-03]
    pub fn ouvrir(fichier: &Path) -> Resultat<Self> {
        if let Some(dossier) = fichier.parent() {
            std::fs::create_dir_all(dossier)?;
        }
        match Self::preparer(Connection::open(fichier)?) {
            Ok(base) => Ok(base),
            Err(Erreur::Base(e))
                if e.sqlite_error_code() == Some(rusqlite::ErrorCode::NotADatabase) =>
            {
                std::fs::rename(fichier, fichier.with_extension("sqlite.ancien"))?;
                Self::preparer(Connection::open(fichier)?)
            }
            Err(e) => Err(e),
        }
    }

    fn preparer(base: Connection) -> Resultat<Self> {
        base.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;",
        )?;
        let version: i64 = base.query_row("PRAGMA user_version", [], |l| l.get(0))?;
        if version == 0 {
            base.execute_batch(&format!("BEGIN; {SCHEMA} COMMIT;"))?;
        }
        Ok(Self(Mutex::new(base)))
    }

    fn base(&self) -> MutexGuard<'_, Connection> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    // [DON-04]
    pub fn favoris(&self) -> Resultat<Vec<Favori>> {
        let base = self.base();
        let mut requete = base
            .prepare("SELECT id, parent, titre, url FROM favoris ORDER BY url IS NOT NULL, id")?;
        let liste = requete.query_map([], |l| {
            Ok(Favori {
                id: l.get(0)?,
                parent: l.get(1)?,
                titre: l.get(2)?,
                url: l.get(3)?,
            })
        })?;
        Ok(liste.collect::<Result<_, _>>()?)
    }

    pub fn creer_dossier(&self, titre: &str) -> Resultat<()> {
        let titre = court(titre);
        if titre.is_empty() {
            return Err(Erreur::Reglage("un dossier a besoin d'un nom"));
        }
        self.base()
            .execute("INSERT INTO favoris(titre) VALUES (?1)", [titre])?;
        Ok(())
    }

    // [DON-05]
    pub fn basculer(&self, titre: &str, url: &str) -> Resultat<bool> {
        if !retenue(url) {
            return Err(Erreur::Reglage("cette page ne peut pas être un favori"));
        }
        let base = self.base();
        if base.execute("DELETE FROM favoris WHERE url = ?1", [url])? > 0 {
            return Ok(false);
        }
        base.execute(
            "INSERT INTO favoris(titre, url) VALUES (?1, ?2)",
            params![court(titre), url],
        )?;
        Ok(true)
    }

    pub fn supprimer(&self, id: i64) -> Resultat<()> {
        self.base()
            .execute("DELETE FROM favoris WHERE id = ?1", [id])?;
        Ok(())
    }

    // [DON-06]
    pub fn deplacer(&self, id: i64, parent: Option<i64>) -> Resultat<()> {
        let base = self.base();
        let mut etape = parent;
        while let Some(p) = etape {
            if p == id {
                return Err(Erreur::Reglage("un dossier ne va pas dans lui-même"));
            }
            let (haut, dossier): (Option<i64>, bool) = base
                .query_row(
                    "SELECT parent, url IS NULL FROM favoris WHERE id = ?1",
                    [p],
                    |l| Ok((l.get(0)?, l.get(1)?)),
                )
                .optional()?
                .ok_or(Erreur::Reglage("ce dossier n'existe plus"))?;
            if !dossier {
                return Err(Erreur::Reglage(
                    "un favori ne peut pas en contenir un autre",
                ));
            }
            etape = haut;
        }
        base.execute(
            "UPDATE favoris SET parent = ?2 WHERE id = ?1",
            params![id, parent],
        )?;
        Ok(())
    }

    // [DON-07]
    pub fn importer_favoris(&self, source: &str, noeuds: &[Noeud]) -> Resultat<usize> {
        let mut base = self.base();
        let lot = base.transaction()?;
        let racine = dossier(&lot, None, source)?;
        let total = ranger(&lot, racine, noeuds, 0)?;
        lot.commit()?;
        Ok(total)
    }

    // [DON-08]
    pub fn visiter(&self, url: &str, titre: &str) -> Resultat<()> {
        if retenue(url) {
            let maintenant = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or_default());
            self.base().execute(
                "INSERT INTO visites(url, titre, derniere) VALUES (?1, ?2, ?3)
                 ON CONFLICT(url) DO UPDATE SET nombre = nombre + 1, derniere = excluded.derniere,
                 titre = CASE excluded.titre WHEN '' THEN titre ELSE excluded.titre END",
                params![url, court(titre), maintenant],
            )?;
        }
        Ok(())
    }

    pub fn titrer(&self, url: &str, titre: &str) -> Resultat<()> {
        self.base().execute(
            "UPDATE visites SET titre = ?2 WHERE url = ?1",
            params![url, court(titre)],
        )?;
        Ok(())
    }

    // [DON-09]
    pub fn historique(&self, texte: &str, debut: u32) -> Resultat<Vec<Visite>> {
        let motif = format!(
            "%{}%",
            texte
                .trim()
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        );
        let base = self.base();
        let mut requete = base.prepare(
            "SELECT url, titre, nombre, derniere FROM visites
             WHERE url LIKE ?1 ESCAPE '\\' OR titre LIKE ?1 ESCAPE '\\'
             ORDER BY derniere DESC LIMIT 100 OFFSET ?2",
        )?;
        let liste = requete.query_map(params![motif, debut], |l| {
            Ok(Visite {
                url: l.get(0)?,
                titre: l.get(1)?,
                nombre: l.get(2)?,
                derniere: l.get(3)?,
            })
        })?;
        Ok(liste.collect::<Result<_, _>>()?)
    }

    pub fn oublier(&self, url: Option<&str>) -> Resultat<()> {
        let base = self.base();
        match url {
            Some(url) => base.execute("DELETE FROM visites WHERE url = ?1", [url])?,
            None => {
                let n = base.execute("DELETE FROM visites", [])?;
                base.execute_batch("PRAGMA wal_checkpoint(TRUNCATE); VACUUM;")?;
                n
            }
        };
        Ok(())
    }

    // [DON-10]
    pub fn importer_visites(&self, visites: &[Visite]) -> Resultat<usize> {
        let mut base = self.base();
        let lot = base.transaction()?;
        let mut total = 0;
        {
            let mut requete = lot.prepare(
                "INSERT INTO visites(url, titre, nombre, derniere) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(url) DO UPDATE SET nombre = max(nombre, excluded.nombre),
                 derniere = max(derniere, excluded.derniere),
                 titre = CASE titre WHEN '' THEN excluded.titre ELSE titre END",
            )?;
            for v in visites.iter().filter(|v| retenue(&v.url)) {
                total += requete.execute(params![
                    v.url,
                    court(&v.titre),
                    v.nombre.max(1),
                    v.derniere
                ])?;
            }
        }
        lot.commit()?;
        Ok(total)
    }
}

fn dossier(base: &Connection, parent: Option<i64>, titre: &str) -> Resultat<i64> {
    let titre = court(titre);
    let connu = base
        .query_row(
            "SELECT id FROM favoris WHERE parent IS ?1 AND titre = ?2 AND url IS NULL",
            params![parent, titre],
            |l| l.get(0),
        )
        .optional()?;
    if let Some(id) = connu {
        return Ok(id);
    }
    base.execute(
        "INSERT INTO favoris(parent, titre) VALUES (?1, ?2)",
        params![parent, titre],
    )?;
    Ok(base.last_insert_rowid())
}

fn ranger(base: &Connection, parent: i64, noeuds: &[Noeud], niveau: u8) -> Resultat<usize> {
    let mut total = 0;
    for noeud in noeuds {
        match noeud {
            Noeud::Page { titre, url } if retenue(url) => {
                total += base.execute(
                    "INSERT INTO favoris(parent, titre, url) SELECT ?1, ?2, ?3
                     WHERE NOT EXISTS (SELECT 1 FROM favoris WHERE parent = ?1 AND url = ?3)",
                    params![parent, court(titre), url],
                )?;
            }
            Noeud::Dossier { titre, contenu } if !contenu.is_empty() && niveau < 30 => {
                let id = dossier(base, Some(parent), titre)?;
                total += ranger(base, id, contenu, niveau + 1)?;
            }
            _ => {}
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn neuve() -> Donnees {
        Donnees::preparer(Connection::open_in_memory().unwrap()).unwrap()
    }

    fn page(url: &str) -> Noeud {
        Noeud::Page {
            titre: url.into(),
            url: url.into(),
        }
    }

    #[test]
    fn favoris_et_dossiers() {
        let d = neuve();
        assert!(d.basculer("A", "https://a.fr/").unwrap());
        d.creer_dossier("Musique").unwrap();
        let f = d.favoris().unwrap();
        let (dossier, a) = (f[0].id, f[1].id);
        d.deplacer(a, Some(dossier)).unwrap();
        assert!(d.deplacer(dossier, Some(dossier)).is_err());
        assert!(d.deplacer(dossier, Some(a)).is_err());
        assert!(d.basculer("x", "javascript:alert(1)").is_err());
        d.supprimer(dossier).unwrap();
        assert!(d.favoris().unwrap().is_empty());
    }

    #[test]
    fn import_repete_sans_doublon() {
        let d = neuve();
        let lot = [
            page("https://a.fr/"),
            page("file:///c:/x"),
            Noeud::Dossier {
                titre: "Dev".into(),
                contenu: vec![page("https://b.fr/")],
            },
            Noeud::Dossier {
                titre: "Vide".into(),
                contenu: vec![],
            },
        ];
        assert_eq!(d.importer_favoris("Zen", &lot).unwrap(), 2);
        assert_eq!(d.importer_favoris("Zen", &lot).unwrap(), 0);
        assert_eq!(d.favoris().unwrap().len(), 4);
    }

    #[test]
    fn historique_cherche_et_oublie() {
        let d = neuve();
        d.visiter("https://a.fr/100%", "").unwrap();
        d.visiter("https://a.fr/100%", "Cent").unwrap();
        d.visiter("https://b.fr/", "B").unwrap();
        d.visiter("about:blank", "non").unwrap();
        assert_eq!(d.historique("", 0).unwrap().len(), 2);
        let trouve = d.historique("0%", 0).unwrap();
        assert_eq!(
            (trouve.len(), trouve[0].nombre, trouve[0].titre.as_str()),
            (1, 2, "Cent")
        );
        let ancienne = Visite {
            url: "https://b.fr/".into(),
            titre: "Z".into(),
            nombre: 9,
            derniere: 5,
        };
        d.importer_visites(&[ancienne]).unwrap();
        let b = &d.historique("b.fr", 0).unwrap()[0];
        assert_eq!((b.nombre, b.titre.as_str()), (9, "B"));
        assert!(b.derniere > 5);
        d.oublier(Some("https://b.fr/")).unwrap();
        assert_eq!(d.historique("", 0).unwrap().len(), 1);
        d.oublier(None).unwrap();
        assert!(d.historique("", 0).unwrap().is_empty());
    }

    #[test]
    fn base_abimee_mise_de_cote() {
        let dossier = std::env::temp_dir().join(format!("rhomb-base-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let f = dossier.join("donnees.sqlite");
        std::fs::write(
            &f,
            "ceci n'est pas une base de données, vraiment pas du tout",
        )
        .unwrap();
        assert!(Donnees::ouvrir(&f).unwrap().favoris().unwrap().is_empty());
        assert!(f.with_extension("sqlite.ancien").exists());
        std::fs::remove_dir_all(dossier).unwrap();
    }
}
