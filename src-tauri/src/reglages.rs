use crate::adresse::Moteur;
use crate::erreurs::{Erreur, Resultat};
use crate::protection;
use serde::{Deserialize, Serialize};
use std::path::Path;
use url::Url;

// [REG-01]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Reglages {
    pub accent: String,
    pub teinte: String,
    pub verre: bool,
    pub nacre: bool,
    pub durete: u8,
    pub flou: u8,
    pub arrondi: u8,
    pub moteur: Moteur,
    pub video_auto: bool,
    pub smartscreen: bool,
    pub reprendre: bool,
    pub maj_auto: bool,
    pub colonne: u16,
    pub colonne_visible: bool,
    pub historique: bool,
    pub mots_de_passe: bool,
    pub formulaires: bool,
    pub proxy: String,
    pub pubs: bool,
    pub cookies: bool,
    pub proposer: bool,
    pub exemptes: Vec<String>,
    pub jamais: Vec<String>,
}

impl Default for Reglages {
    fn default() -> Self {
        Self {
            accent: "#ff1654".into(),
            teinte: "#0e0e10".into(),
            verre: true,
            nacre: false,
            durete: 58,
            flou: 24,
            arrondi: 20,
            moteur: Moteur::default(),
            video_auto: true,
            smartscreen: true,
            reprendre: true,
            maj_auto: true,
            colonne: 264,
            colonne_visible: true,
            historique: true,
            mots_de_passe: false,
            formulaires: true,
            proxy: String::new(),
            pubs: true,
            cookies: true,
            proposer: true,
            exemptes: Vec::new(),
            jamais: Vec::new(),
        }
    }
}

impl Reglages {
    // [REG-02]
    pub fn verifier(&self) -> Resultat<()> {
        let couleur = |c: &str| {
            c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())
        };
        if !couleur(&self.accent) || !couleur(&self.teinte) {
            return Err(Erreur::Reglage("couleur invalide"));
        }
        if !(20..=100).contains(&self.durete) || self.flou > 50 || self.arrondi > 32 {
            return Err(Erreur::Reglage("valeur hors limites"));
        }
        if !(180..=480).contains(&self.colonne) {
            return Err(Erreur::Reglage("largeur de colonne hors limites"));
        }
        if !self.proxy.is_empty() && protection::proxy(&self.proxy).is_none() {
            return Err(Erreur::Reglage(
                "le proxy s'écrit socks5://adresse:port ou http://adresse:port",
            ));
        }
        let trop = |l: &[String]| l.len() > 2000 || l.iter().any(|s| s.len() > 300);
        if trop(&self.exemptes) || trop(&self.jamais) {
            return Err(Erreur::Reglage("trop de sites"));
        }
        Ok(())
    }

    // [REG-06]
    pub fn exempte(&self, page: &Url) -> bool {
        let nu = |h: &str| h.strip_prefix("www.").unwrap_or(h).to_owned();
        page.host_str()
            .is_some_and(|h| self.exemptes.iter().any(|e| nu(e) == nu(h)))
    }

    // [REG-03]
    pub fn charger(fichier: &Path) -> Self {
        let Ok(texte) = std::fs::read_to_string(fichier) else {
            return Self::default();
        };
        match serde_json::from_str::<Self>(&texte) {
            Ok(r) if r.verifier().is_ok() => r,
            _ => {
                let _ = std::fs::copy(fichier, fichier.with_extension("json.ancien"));
                Self::default()
            }
        }
    }

    // [REG-04]
    pub fn enregistrer(&self, fichier: &Path) -> Resultat<()> {
        self.verifier()?;
        ecrire(fichier, &serde_json::to_vec_pretty(self)?)
    }
}

// [REG-05]
pub fn ecrire(fichier: &Path, contenu: &[u8]) -> Resultat<()> {
    if let Some(dossier) = fichier.parent() {
        std::fs::create_dir_all(dossier)?;
    }
    let brouillon = fichier.with_extension("json.nouveau");
    let mut sortie = std::fs::File::create(&brouillon)?;
    std::io::Write::write_all(&mut sortie, contenu)?;
    sortie.sync_all()?;
    drop(sortie);
    std::fs::rename(brouillon, fichier)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aller_retour_et_fichier_abime() {
        let dossier = std::env::temp_dir().join(format!("rhomb-{}", std::process::id()));
        let fichier = dossier.join("reglages.json");
        let r = Reglages {
            flou: 12,
            nacre: true,
            ..Default::default()
        };
        r.enregistrer(&fichier).unwrap();
        assert_eq!(Reglages::charger(&fichier), r);
        std::fs::write(&fichier, "{ cassé").unwrap();
        assert_eq!(Reglages::charger(&fichier), Reglages::default());
        assert!(fichier.with_extension("json.ancien").exists());
        std::fs::remove_dir_all(dossier).unwrap();
    }

    #[test]
    fn refus() {
        for r in [
            Reglages {
                accent: "red;}".into(),
                ..Default::default()
            },
            Reglages {
                teinte: "#é1234".into(),
                ..Default::default()
            },
            Reglages {
                durete: 5,
                ..Default::default()
            },
        ] {
            assert!(r.verifier().is_err());
        }
    }
}
