use crate::adresse;
use crate::erreurs::{Erreur, Resultat};
use crate::onglets::Onglets;
use crate::protection;
use crate::reglages::Reglages;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tauri::webview::{NewWindowResponse, PageLoadEvent, WebviewBuilder};
use tauri::{
    AppHandle, Emitter, EventTarget, LogicalPosition, LogicalSize, Manager, Rect, Webview,
    WebviewUrl,
};
use url::Url;

pub const FENETRE: &str = "principale";
pub const CADRE: &str = "cadre";

// [PAG-01]
#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct Zone {
    pub x: f64,
    pub y: f64,
    pub largeur: f64,
    pub hauteur: f64,
}

impl Zone {
    fn position(self) -> LogicalPosition<f64> {
        LogicalPosition::new(self.x.max(0.0), self.y.max(0.0))
    }

    fn taille(self) -> LogicalSize<f64> {
        LogicalSize::new(self.largeur.max(1.0), self.hauteur.max(1.0))
    }

    pub fn cadre(self) -> Rect {
        Rect {
            position: self.position().into(),
            size: self.taille().into(),
        }
    }
}

// [PAG-02]
#[derive(Default)]
pub struct Interieur {
    pub onglets: Onglets,
    pub zone: Zone,
    pub interne: Option<String>,
    pub reglages: Reglages,
}

pub struct Etat {
    interieur: Mutex<Interieur>,
    pub fichier: PathBuf,
    pub smartscreen_au_depart: bool,
}

impl Etat {
    pub fn nouveau(fichier: PathBuf) -> Self {
        let reglages = Reglages::charger(&fichier);
        let smartscreen_au_depart = reglages.smartscreen;
        let interieur = Interieur {
            reglages,
            interne: Some("accueil".into()),
            ..Default::default()
        };
        Self {
            interieur: Mutex::new(interieur),
            fichier,
            smartscreen_au_depart,
        }
    }

    pub fn lire(&self) -> MutexGuard<'_, Interieur> {
        self.interieur
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

// [PAG-03]
#[derive(Clone, Serialize)]
pub struct Instantane {
    #[serde(flatten)]
    onglets: Onglets,
    interne: Option<String>,
}

pub fn instantane(app: &AppHandle) -> Instantane {
    let etat = app.state::<Etat>();
    let i = etat.lire();
    Instantane {
        onglets: i.onglets.clone(),
        interne: i.interne.clone(),
    }
}

pub fn annoncer(app: &AppHandle) {
    let _ = app.emit_to(EventTarget::webview(CADRE), "etat", instantane(app));
}

fn etiquette(id: u32) -> String {
    format!("onglet-{id}")
}

pub fn page(app: &AppHandle, id: u32) -> Resultat<Webview> {
    app.get_webview(&etiquette(id)).ok_or(Erreur::Onglet)
}

// [PAG-04]
fn creer(app: &AppHandle, id: u32, url: Url) -> Resultat<()> {
    let fenetre = app.get_window(FENETRE).ok_or(Erreur::Onglet)?;
    let etat = app.state::<Etat>();
    let depart = etat.smartscreen_au_depart;
    let (zone, smartscreen) = {
        let i = etat.lire();
        (i.zone, i.reglages.smartscreen)
    };
    let (pour_titre, pour_page, pour_lien) = (app.clone(), app.clone(), app.clone());
    let vue = WebviewBuilder::new(etiquette(id), WebviewUrl::External(url))
        .additional_browser_args(protection::options(depart))
        .zoom_hotkeys_enabled(true)
        .disable_drag_drop_handler()
        .on_navigation(adresse::permise)
        .on_document_title_changed(move |_, titre| {
            modifier(&pour_titre, id, |o| {
                o.titre = titre.chars().take(200).collect()
            });
        })
        .on_page_load(move |_, charge| {
            let fini = charge.event() == PageLoadEvent::Finished;
            let url = charge.url().to_string();
            modifier(&pour_page, id, |o| {
                o.charge = !fini;
                o.url = url;
            });
        })
        .on_new_window(move |url, _| {
            if matches!(url.scheme(), "http" | "https") && adresse::permise(&url) {
                let app = pour_lien.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = ouvrir(&app, url);
                });
            }
            NewWindowResponse::Deny
        });
    let vue = fenetre.add_child(vue, zone.position(), zone.taille())?;
    if !smartscreen {
        protection::regler(&vue, false)?;
    }
    Ok(())
}

fn modifier(app: &AppHandle, id: u32, change: impl FnOnce(&mut crate::onglets::Onglet)) {
    if let Some(o) = app.state::<Etat>().lire().onglets.trouver(id) {
        change(o);
    }
    annoncer(app);
}

// [PAG-05]
pub fn ouvrir(app: &AppHandle, url: Url) -> Resultat<()> {
    let id = {
        let etat = app.state::<Etat>();
        let mut i = etat.lire();
        i.interne = None;
        i.onglets.ajouter(url.as_str())
    };
    if let Err(e) = creer(app, id, url) {
        app.state::<Etat>().lire().onglets.retirer(id);
        annoncer(app);
        return Err(e);
    }
    disposer(app)
}

// [PAG-06]
pub fn disposer(app: &AppHandle) -> Resultat<()> {
    let (liste, visible, zone) = {
        let etat = app.state::<Etat>();
        let i = etat.lire();
        let visible = if i.interne.is_none() {
            i.onglets.actif
        } else {
            None
        };
        (i.onglets.liste.clone(), visible, i.zone)
    };
    for onglet in &liste {
        if Some(onglet.id) != visible
            && let Ok(vue) = page(app, onglet.id)
        {
            vue.hide()?;
        }
    }
    if let Some(id) = visible {
        let vue = page(app, id)?;
        vue.set_bounds(zone.cadre())?;
        vue.show()?;
        vue.set_focus()?;
    }
    annoncer(app);
    Ok(())
}

// [PAG-07]
pub fn activer(app: &AppHandle, id: u32) -> Resultat<()> {
    let reveil = {
        let etat = app.state::<Etat>();
        let mut i = etat.lire();
        let onglet = i.onglets.trouver(id).ok_or(Erreur::Onglet)?;
        let reveil = onglet.veille.then(|| onglet.url.clone());
        onglet.veille = false;
        onglet.charge |= reveil.is_some();
        i.onglets.actif = Some(id);
        i.interne = None;
        reveil
    };
    if let Some(url) = reveil {
        let url = Url::parse(&url).map_err(|_| Erreur::Onglet)?;
        creer(app, id, url)?;
    }
    disposer(app)
}

// [PAG-08]
pub fn fermer(app: &AppHandle, id: u32) -> Resultat<()> {
    let suivant = {
        let etat = app.state::<Etat>();
        let mut i = etat.lire();
        if !i.onglets.retirer(id) {
            return Err(Erreur::Onglet);
        }
        if i.onglets.liste.is_empty() {
            i.interne = Some("accueil".into());
        }
        i.onglets.actif.filter(|_| i.interne.is_none())
    };
    if let Ok(vue) = page(app, id) {
        vue.close()?;
    }
    match suivant {
        Some(id) => activer(app, id),
        None => disposer(app),
    }
}

// [PAG-09]
pub fn endormir(app: &AppHandle, id: u32) -> Resultat<()> {
    if app.state::<Etat>().lire().onglets.endormir(id) {
        page(app, id)?.close()?;
    }
    annoncer(app);
    Ok(())
}
