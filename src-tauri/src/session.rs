use crate::adresse;
use crate::erreurs::Resultat;
use crate::onglets::Onglets;
use crate::reglages::ecrire;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;
use url::Url;

// [SES-01]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    onglets: Vec<Page>,
    actif: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Page {
    url: String,
    titre: String,
}

impl Session {
    pub fn de(onglets: &Onglets) -> Self {
        Self {
            actif: onglets
                .liste
                .iter()
                .position(|o| Some(o.id) == onglets.actif)
                .unwrap_or_default(),
            onglets: onglets
                .liste
                .iter()
                .map(|o| Page {
                    url: o.url.clone(),
                    titre: o.titre.clone(),
                })
                .collect(),
        }
    }

    // [SES-02]
    pub fn lire(fichier: &Path) -> Self {
        std::fs::read(fichier)
            .ok()
            .and_then(|t| serde_json::from_slice(&t).ok())
            .unwrap_or_default()
    }

    pub fn pages(self) -> (Vec<(String, String)>, usize) {
        let sure = |u: &str| {
            Url::parse(u)
                .is_ok_and(|u| matches!(u.scheme(), "http" | "https") && adresse::permise(&u))
        };
        let avant = self
            .onglets
            .iter()
            .take(self.actif)
            .filter(|p| sure(&p.url))
            .count();
        let pages = self
            .onglets
            .into_iter()
            .filter(|p| sure(&p.url))
            .take(500)
            .map(|p| (p.url, p.titre.chars().take(200).collect()))
            .collect();
        (pages, avant)
    }

    pub fn ecrire(&self, fichier: &Path) -> Resultat<()> {
        ecrire(fichier, &serde_json::to_vec(self)?)
    }
}

// [SES-03]
pub fn gardien(fichier: PathBuf) -> Sender<Session> {
    let (envoi, reception) = channel();
    std::thread::spawn(move || veiller(&fichier, &reception));
    envoi
}

fn veiller(fichier: &Path, reception: &Receiver<Session>) {
    let mut derniere = None;
    while let Ok(mut session) = reception.recv() {
        while let Ok(suite) = reception.recv_timeout(Duration::from_millis(600)) {
            session = suite;
        }
        if derniere.as_ref() != Some(&session) && session.ecrire(fichier).is_ok() {
            derniere = Some(session);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ecarte_les_adresses_interdites() {
        let page = |u: &str| Page {
            url: u.into(),
            titre: "t".into(),
        };
        let s = Session {
            onglets: vec![
                page("file:///c:/x"),
                page("https://a.fr/"),
                page("http://tauri.localhost/"),
                page("https://b.fr/"),
            ],
            actif: 3,
        };
        let (pages, actif) = s.pages();
        assert_eq!(
            pages.iter().map(|p| p.0.as_str()).collect::<Vec<_>>(),
            ["https://a.fr/", "https://b.fr/"]
        );
        assert_eq!(actif, 1);
    }

    #[test]
    fn fichier_abime_ou_absent() {
        let f = std::env::temp_dir().join(format!("rhomb-session-{}.json", std::process::id()));
        assert_eq!(Session::lire(&f), Session::default());
        let mut o = Onglets::default();
        o.ajouter("https://a.fr/");
        Session::de(&o).ecrire(&f).unwrap();
        assert_eq!(Session::lire(&f), Session::de(&o));
        std::fs::write(&f, "[").unwrap();
        assert_eq!(Session::lire(&f), Session::default());
        std::fs::remove_file(f).unwrap();
    }
}
