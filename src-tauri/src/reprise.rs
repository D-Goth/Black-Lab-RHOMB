use crate::donnees::{Noeud, Visite};
use crate::erreurs::{Erreur, Resultat};
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};

const LIMITE: u32 = 20_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Famille {
    Chromium,
    Firefox,
}

// [REP-01]
#[derive(Debug, Clone, Serialize)]
pub struct Source {
    pub cle: String,
    pub nom: String,
    pub profil: String,
    #[serde(skip)]
    famille: Famille,
    #[serde(skip)]
    dossier: PathBuf,
}

// [REP-02]
const CONNUS: [(&str, &str, &str, Famille); 11] = [
    (
        "Chrome",
        "LOCALAPPDATA",
        "Google/Chrome/User Data",
        Famille::Chromium,
    ),
    (
        "Edge",
        "LOCALAPPDATA",
        "Microsoft/Edge/User Data",
        Famille::Chromium,
    ),
    (
        "Brave",
        "LOCALAPPDATA",
        "BraveSoftware/Brave-Browser/User Data",
        Famille::Chromium,
    ),
    (
        "Vivaldi",
        "LOCALAPPDATA",
        "Vivaldi/User Data",
        Famille::Chromium,
    ),
    (
        "Chromium",
        "LOCALAPPDATA",
        "Chromium/User Data",
        Famille::Chromium,
    ),
    (
        "Opera",
        "APPDATA",
        "Opera Software/Opera Stable",
        Famille::Chromium,
    ),
    (
        "Opera GX",
        "APPDATA",
        "Opera Software/Opera GX Stable",
        Famille::Chromium,
    ),
    (
        "Firefox",
        "APPDATA",
        "Mozilla/Firefox/Profiles",
        Famille::Firefox,
    ),
    ("Zen", "APPDATA", "zen/Profiles", Famille::Firefox),
    (
        "LibreWolf",
        "APPDATA",
        "librewolf/Profiles",
        Famille::Firefox,
    ),
    ("Waterfox", "APPDATA", "Waterfox/Profiles", Famille::Firefox),
];

pub fn sources() -> Vec<Source> {
    CONNUS
        .iter()
        .filter_map(|(nom, racine, chemin, famille)| {
            let racine = PathBuf::from(std::env::var_os(racine)?).join(chemin);
            Some(profils(nom, &racine, *famille))
        })
        .flatten()
        .collect()
}

fn profils(nom: &str, racine: &Path, famille: Famille) -> Vec<Source> {
    let temoins: &[&str] = match famille {
        Famille::Chromium => &["Bookmarks", "History"],
        Famille::Firefox => &["places.sqlite"],
    };
    let mut dossiers: Vec<PathBuf> = std::fs::read_dir(racine)
        .into_iter()
        .flatten()
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.is_dir())
        .collect();
    dossiers.push(racine.to_path_buf());
    dossiers.sort();
    dossiers
        .into_iter()
        .filter(|d| temoins.iter().any(|t| d.join(t).is_file()))
        .map(|dossier| {
            let profil = dossier
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            Source {
                cle: format!("{nom}/{profil}"),
                nom: nom.into(),
                profil,
                famille,
                dossier,
            }
        })
        .collect()
}

impl Source {
    // [REP-03]
    pub fn favoris(&self) -> Resultat<Vec<Noeud>> {
        match self.famille {
            Famille::Chromium => {
                let fichier = self.dossier.join("Bookmarks");
                if !fichier.is_file() {
                    return Ok(Vec::new());
                }
                chromium_favoris(&serde_json::from_slice(&std::fs::read(fichier)?)?)
            }
            Famille::Firefox => {
                self.avec_copie("places.sqlite", |base| firefox_favoris(base, None, 0))
            }
        }
    }

    // [REP-04]
    pub fn visites(&self) -> Resultat<Vec<Visite>> {
        let (fichier, requete) = match self.famille {
            Famille::Chromium => (
                "History",
                "SELECT url, title, visit_count, last_visit_time / 1000000 - 11644473600 FROM urls
                 WHERE hidden = 0 AND last_visit_time > 0 ORDER BY last_visit_time DESC LIMIT ?1",
            ),
            Famille::Firefox => (
                "places.sqlite",
                "SELECT url, coalesce(title, ''), visit_count, last_visit_date / 1000000 FROM moz_places
                 WHERE hidden = 0 AND last_visit_date > 0 ORDER BY last_visit_date DESC LIMIT ?1",
            ),
        };
        if !self.dossier.join(fichier).is_file() {
            return Ok(Vec::new());
        }
        self.avec_copie(fichier, |base| {
            let mut requete = base.prepare(requete)?;
            let liste = requete.query_map([LIMITE], |l| {
                Ok(Visite {
                    url: l.get(0)?,
                    titre: l.get(1)?,
                    nombre: l.get(2)?,
                    derniere: l.get(3)?,
                })
            })?;
            Ok(liste.collect::<Result<_, _>>()?)
        })
    }

    // [REP-05]
    fn avec_copie<T>(
        &self,
        nom: &str,
        lire: impl FnOnce(&Connection) -> Resultat<T>,
    ) -> Resultat<T> {
        let abri = tempfile::tempdir()?;
        for suffixe in ["", "-wal", "-journal"] {
            let origine = self.dossier.join(format!("{nom}{suffixe}"));
            if origine.is_file() {
                std::fs::copy(&origine, abri.path().join(format!("{nom}{suffixe}")))
                    .map_err(|_| Erreur::Occupe(self.nom.clone()))?;
            }
        }
        let base = Connection::open_with_flags(
            abri.path().join(nom),
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        lire(&base)
    }
}

// [REP-06]
fn chromium_favoris(json: &Value) -> Resultat<Vec<Noeud>> {
    let racines = json["roots"].as_object().ok_or(Erreur::Format)?;
    Ok(["bookmark_bar", "other", "synced", "mobile"]
        .iter()
        .filter_map(|cle| racines.get(*cle))
        .filter_map(|r| chromium_noeud(r, 0))
        .flat_map(|n| match n {
            Noeud::Dossier { contenu, .. } => contenu,
            page @ Noeud::Page { .. } => vec![page],
        })
        .collect())
}

fn chromium_noeud(json: &Value, niveau: u8) -> Option<Noeud> {
    let titre = json["name"].as_str().unwrap_or_default().to_owned();
    match json["type"].as_str()? {
        "url" => Some(Noeud::Page {
            titre,
            url: json["url"].as_str()?.to_owned(),
        }),
        "folder" if niveau < 30 => Some(Noeud::Dossier {
            titre,
            contenu: json["children"]
                .as_array()?
                .iter()
                .filter_map(|n| chromium_noeud(n, niveau + 1))
                .collect(),
        }),
        _ => None,
    }
}

// [REP-07]
fn firefox_favoris(base: &Connection, parent: Option<i64>, niveau: u8) -> Resultat<Vec<Noeud>> {
    let Some(parent) = parent else {
        let mut requete = base.prepare(
            "SELECT id FROM moz_bookmarks WHERE guid IN ('toolbar_____', 'menu________', 'unfiled_____', 'mobile______') ORDER BY guid = 'toolbar_____' DESC, id",
        )?;
        let racines: Vec<i64> = requete
            .query_map([], |l| l.get(0))?
            .collect::<Result<_, _>>()?;
        let mut tout = Vec::new();
        for id in racines {
            tout.extend(firefox_favoris(base, Some(id), 1)?);
        }
        return Ok(tout);
    };
    let mut requete = base.prepare(
        "SELECT b.id, b.type, coalesce(b.title, ''), p.url FROM moz_bookmarks b
         LEFT JOIN moz_places p ON p.id = b.fk WHERE b.parent = ?1 ORDER BY b.position",
    )?;
    let lignes: Vec<(i64, i64, String, Option<String>)> = requete
        .query_map([parent], |l| {
            Ok((l.get(0)?, l.get(1)?, l.get(2)?, l.get(3)?))
        })?
        .collect::<Result<_, _>>()?;
    let mut noeuds = Vec::new();
    for (id, genre, titre, url) in lignes {
        match (genre, url) {
            (1, Some(url)) => noeuds.push(Noeud::Page { titre, url }),
            (2, _) if niveau < 30 => noeuds.push(Noeud::Dossier {
                titre,
                contenu: firefox_favoris(base, Some(id), niveau + 1)?,
            }),
            _ => {}
        }
    }
    Ok(noeuds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profil_chromium() {
        let racine = tempfile::tempdir().unwrap();
        let profil = racine.path().join("Default");
        std::fs::create_dir(&profil).unwrap();
        std::fs::write(
            profil.join("Bookmarks"),
            r#"{"roots":{"bookmark_bar":{"type":"folder","name":"Barre","children":[
            {"type":"url","name":"A","url":"https://a.fr/"},
            {"type":"folder","name":"Dev","children":[{"type":"url","name":"B","url":"https://b.fr/"}]}]},
            "other":{"type":"folder","name":"Autres","children":[]}}}"#,
        )
        .unwrap();
        let base = Connection::open(profil.join("History")).unwrap();
        base.execute_batch(
            "CREATE TABLE urls(url, title, visit_count, last_visit_time, hidden);
             INSERT INTO urls VALUES ('https://a.fr/', 'A', 3, 13400000000000000, 0), ('https://c.fr/', '', 1, 13300000000000000, 1);",
        )
        .unwrap();
        drop(base);
        let s = profils("Chrome", racine.path(), Famille::Chromium);
        assert_eq!((s.len(), s[0].cle.as_str()), (1, "Chrome/Default"));
        let f = s[0].favoris().unwrap();
        assert_eq!(f.len(), 2);
        assert!(
            matches!(&f[1], Noeud::Dossier { titre, contenu } if titre == "Dev" && contenu.len() == 1)
        );
        let v = s[0].visites().unwrap();
        assert_eq!((v.len(), v[0].derniere), (1, 1_755_526_400));
    }

    #[test]
    fn profil_firefox() {
        let racine = tempfile::tempdir().unwrap();
        let profil = racine.path().join("abc.Default (release)");
        std::fs::create_dir(&profil).unwrap();
        let base = Connection::open(profil.join("places.sqlite")).unwrap();
        base.execute_batch(
            "CREATE TABLE moz_places(id, url, title, visit_count, last_visit_date, hidden);
             CREATE TABLE moz_bookmarks(id, type, fk, parent, position, title, guid);
             INSERT INTO moz_places VALUES (1, 'https://a.fr/', NULL, 2, 1700000000000000, 0);
             INSERT INTO moz_bookmarks VALUES (3, 2, NULL, 1, 0, 'toolbar', 'toolbar_____'),
             (9, 2, NULL, 3, 0, 'Musique', 'x'), (10, 1, 1, 9, 0, 'A', 'y');",
        )
        .unwrap();
        drop(base);
        let s = profils("Zen", racine.path(), Famille::Firefox);
        assert_eq!(s.len(), 1);
        assert!(
            matches!(&s[0].favoris().unwrap()[0], Noeud::Dossier { titre, contenu } if titre == "Musique" && contenu.len() == 1)
        );
        assert_eq!(s[0].visites().unwrap()[0].derniere, 1_700_000_000);
    }

    #[test]
    fn dossier_absent_ou_format_inconnu() {
        assert!(profils("X", Path::new("/nulle/part"), Famille::Chromium).is_empty());
        assert!(chromium_favoris(&serde_json::json!({"a": 1})).is_err());
    }
}
