use serde::{Serialize, Serializer};

// [ERR-01]
#[derive(Debug, thiserror::Error)]
pub enum Erreur {
    #[error("Cet onglet n'existe plus.")]
    Onglet,
    #[error("Cette action est réservée à l'interface.")]
    Reservee,
    #[error("Aucune vidéo à détacher sur cette page.")]
    Video,
    #[error("Réglage refusé : {0}.")]
    Reglage(&'static str),
    #[error("Fond d'écran illisible.")]
    Fond,
    #[error("Mise à jour impossible : {0}")]
    MiseAJour(String),
    #[error("Lecture impossible. Fermez {0}, puis réessayez.")]
    Occupe(String),
    #[error("Mot de passe incorrect, ou coffre abîmé.")]
    Coffre,
    #[error("Le coffre est verrouillé.")]
    Ferme,
    #[error("Le coffre a changé dans une autre fenêtre. Verrouillez-le, puis rouvrez-le.")]
    Perime,
    #[error("Ce compte n'existe pas pour cette page.")]
    Compte,
    #[error("Colonnes introuvables : il faut au moins « url » et « password ».")]
    Colonnes,
    #[error("Ce dossier ne contient aucun lien.")]
    Vide,
    #[error("Ce fichier n'a pas le format attendu.")]
    Format,
    #[error("Base de données : {0}")]
    Base(#[from] rusqlite::Error),
    #[error("Erreur système : {0}")]
    Systeme(String),
}

// [ERR-02]
impl From<std::io::Error> for Erreur {
    fn from(e: std::io::Error) -> Self {
        Self::Systeme(e.to_string())
    }
}

impl From<tauri::Error> for Erreur {
    fn from(e: tauri::Error) -> Self {
        Self::Systeme(e.to_string())
    }
}

impl From<serde_json::Error> for Erreur {
    fn from(e: serde_json::Error) -> Self {
        Self::Systeme(e.to_string())
    }
}

impl From<tauri_plugin_updater::Error> for Erreur {
    fn from(e: tauri_plugin_updater::Error) -> Self {
        Self::MiseAJour(match e {
            tauri_plugin_updater::Error::Minisign(_) => {
                "la signature est invalide, rien n'a été installé.".into()
            }
            autre => autre.to_string(),
        })
    }
}

impl Serialize for Erreur {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

pub type Resultat<T> = Result<T, Erreur>;
