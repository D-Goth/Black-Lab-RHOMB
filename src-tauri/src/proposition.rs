use crate::erreurs::{Erreur, Resultat};
use crate::pages::{CADRE, Etat};
use serde::Serialize;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, EventTarget, Manager};
use url::Url;
use zeroize::Zeroizing;

const DELAI: Duration = Duration::from_secs(180);

// [PRP-01]
pub struct Proposition {
    onglet: u32,
    site: String,
    compte: String,
    mot: Zeroizing<String>,
    recue: Instant,
    sure: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Offre {
    onglet: u32,
    site: String,
    compte: String,
    ouvert: bool,
    connu: bool,
}

// [PRP-02]
pub fn recevoir(app: &AppHandle, onglet: u32, page: &Url, compte: String, mot: String) {
    let mot = Zeroizing::new(mot);
    let etat = app.state::<Etat>();
    let site = page.origin().ascii_serialization();
    let voulue = {
        let i = etat.lire();
        i.reglages.proposer && !i.reglages.jamais.contains(&site)
    };
    if !voulue || mot.is_empty() || !etat.coffre.existe() {
        return;
    }
    *etat.proposition() = Some(Proposition {
        onglet,
        site,
        compte,
        mot,
        recue: Instant::now(),
        sure: false,
    });
}

pub fn confirmer(app: &AppHandle, onglet: u32) {
    let etat = app.state::<Etat>();
    let neuve = etat
        .proposition()
        .as_mut()
        .filter(|p| p.onglet == onglet && !p.sure)
        .map(|p| p.sure = true)
        .is_some();
    if neuve && offre(&etat).is_some() {
        let _ = app.emit_to(EventTarget::webview(CADRE), "proposition", ());
    }
}

pub fn abandonner(app: &AppHandle, onglet: u32) {
    let etat = app.state::<Etat>();
    let mut garde = etat.proposition();
    if garde
        .as_ref()
        .is_some_and(|p| p.onglet == onglet && !p.sure)
    {
        *garde = None;
    }
}

// [PRP-03]
pub fn offre(etat: &Etat) -> Option<Offre> {
    let mut garde = etat.proposition();
    if garde.as_ref().is_some_and(|p| p.recue.elapsed() > DELAI) {
        *garde = None;
    }
    let p = garde.as_ref().filter(|p| p.sure)?;
    let deja = etat.coffre.compare(&p.site, &p.compte, &p.mot);
    if deja == Some(true) {
        *garde = None;
        return None;
    }
    Some(Offre {
        onglet: p.onglet,
        site: p.site.clone(),
        compte: p.compte.clone(),
        ouvert: etat.coffre.ouvert(),
        connu: deja == Some(false),
    })
}

pub fn garder(etat: &Etat, compte: &str) -> Resultat<()> {
    let mut garde = etat.proposition();
    let p = garde.as_ref().ok_or(Erreur::Compte)?;
    etat.coffre.ajouter(&p.site, compte, &p.mot)?;
    *garde = None;
    Ok(())
}
