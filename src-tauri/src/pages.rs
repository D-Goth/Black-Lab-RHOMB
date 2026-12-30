use crate::adresse;
use crate::bouclier::Bouclier;
use crate::clavier::{self, Action};
use crate::coffre::Coffre;
use crate::donnees::Donnees;
use crate::erreurs::{Erreur, Resultat};
use crate::onglets::{Onglet, Onglets};
use crate::pont;
use crate::proposition::Proposition;
use crate::protection;
use crate::reglages::Reglages;
use crate::session::{self, Session};
use crate::video::{self, Mode};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tauri::webview::{NewWindowResponse, PageLoadEvent, WebviewBuilder};
use tauri::{
    AppHandle, Emitter, EventTarget, LogicalPosition, LogicalSize, Manager, Rect, Webview,
    WebviewUrl,
};
use url::Url;

pub const FENETRE: &str = "principale";
pub const CADRE: &str = "cadre";
const VIDE: &str = "about:blank";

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
    pub depart: Reglages,
    pub moteur: String,
    pub donnees: Donnees,
    chemin_session: PathBuf,
    pub coffre: Coffre,
    gardien: Mutex<Sender<Session>>,
    pub bouclier: Bouclier,
    proposition: Mutex<Option<Proposition>>,
    compteurs: Mutex<HashMap<u32, Compteur>>,
}

// [PAG-17]
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct Compteur {
    pub bloques: u32,
    pub cookies: Option<String>,
}

impl Etat {
    pub fn nouveau(fichier: PathBuf) -> Resultat<Self> {
        let reglages = Reglages::charger(&fichier);
        let depart = reglages.clone();
        let session = fichier.with_file_name("session.json");
        let mut onglets = Onglets::default();
        if reglages.reprendre {
            let (pages, rang) = Session::lire(&session).pages();
            onglets.reprendre(pages, rang);
        }
        let interieur = Interieur {
            reglages,
            interne: onglets.actif.is_none().then(|| "accueil".into()),
            onglets,
            ..Default::default()
        };
        Ok(Self {
            interieur: Mutex::new(interieur),
            moteur: protection::options(&depart),
            bouclier: Bouclier::nouveau(fichier.with_file_name("listes")),
            proposition: Mutex::new(None),
            compteurs: Mutex::default(),
            coffre: Coffre::nouveau(fichier.with_file_name("coffre.json")),
            donnees: Donnees::ouvrir(&fichier.with_file_name("donnees.sqlite"))?,
            depart,
            fichier,
            gardien: Mutex::new(session::gardien(session.clone())),
            chemin_session: session,
        })
    }

    pub fn proposition(&self) -> MutexGuard<'_, Option<Proposition>> {
        self.proposition
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub fn compter(&self, id: u32, change: impl FnOnce(&mut Compteur)) {
        let mut tous = self
            .compteurs
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        change(tous.entry(id).or_default());
    }

    pub fn compteur(&self, id: u32) -> Compteur {
        self.compteurs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&id)
            .cloned()
            .unwrap_or_default()
    }

    fn session(&self) -> Session {
        let i = self.lire();
        if i.reglages.reprendre {
            Session::de(&i.onglets)
        } else {
            Session::default()
        }
    }

    // [PAG-11]
    fn retenir(&self) {
        let session = self.session();
        let _ = self
            .gardien
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .send(session);
    }

    pub fn retenir_maintenant(&self) {
        let _ = self.session().ecrire(&self.chemin_session);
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
    app.state::<Etat>().retenir();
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
    let (zone, reglages) = {
        let i = etat.lire();
        (i.zone, i.reglages.clone())
    };
    let (pour_titre, pour_page, pour_lien) = (app.clone(), app.clone(), app.clone());
    let vide = Url::parse(VIDE).map_err(|_| Erreur::Onglet)?;
    let vue = WebviewBuilder::new(etiquette(id), WebviewUrl::External(vide))
        .additional_browser_args(&etat.moteur)
        .zoom_hotkeys_enabled(true)
        .disable_drag_drop_handler()
        .on_navigation(adresse::permise)
        .on_document_title_changed(move |_, titre| {
            if titre == VIDE {
                return;
            }
            let titre: String = titre.chars().take(200).collect();
            let url = modifier(&pour_titre, id, |o| o.titre = titre.clone());
            if let Some(url) = url {
                let _ = pour_titre.state::<Etat>().donnees.titrer(&url, &titre);
            }
        })
        .on_page_load(move |_, charge| {
            let fini = charge.event() == PageLoadEvent::Finished;
            let url = charge.url().to_string();
            if url == VIDE {
                return;
            }
            let mut titre = String::new();
            modifier(&pour_page, id, |o| {
                o.charge = !fini;
                o.url.clone_from(&url);
                titre.clone_from(&o.titre);
            });
            let etat = pour_page.state::<Etat>();
            if fini && etat.lire().reglages.historique {
                let _ = etat.donnees.visiter(&url, &titre);
            }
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
    ecouter_clavier(app, &vue)?;
    protection::regler(&vue, &reglages)?;
    pont::installer(app, id, &vue)?;
    vue.navigate(url)?;
    Ok(())
}

fn modifier(app: &AppHandle, id: u32, change: impl FnOnce(&mut Onglet)) -> Option<String> {
    let url = app.state::<Etat>().lire().onglets.trouver(id).map(|o| {
        change(o);
        o.url.clone()
    });
    annoncer(app);
    url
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
pub fn deployer(app: &AppHandle, pages: Vec<(String, String)>, remplacer: bool) -> Resultat<()> {
    let (anciens, premier) = app
        .state::<Etat>()
        .lire()
        .onglets
        .deployer(pages, remplacer);
    for id in anciens {
        if let Ok(vue) = page(app, id) {
            vue.close()?;
        }
    }
    activer(app, premier.ok_or(Erreur::Vide)?)
}

pub fn endormir(app: &AppHandle, id: u32) -> Resultat<()> {
    if app.state::<Etat>().lire().onglets.endormir(id) {
        page(app, id)?.close()?;
    }
    annoncer(app);
    Ok(())
}

// [PAG-12]
// [PAG-16]
pub fn dans_le_profil(
    app: &AppHandle,
    action: impl FnOnce(&Webview) -> Resultat<()>,
) -> Resultat<()> {
    let ouverte = app.webviews().into_values().find(|v| v.label() != CADRE);
    if let Some(vue) = ouverte {
        return action(&vue);
    }
    let vide = Url::parse(VIDE).map_err(|_| Erreur::Onglet)?;
    let passagere = app.get_window(FENETRE).ok_or(Erreur::Onglet)?.add_child(
        WebviewBuilder::new("passagere", WebviewUrl::External(vide))
            .additional_browser_args(&app.state::<Etat>().moteur),
        tauri::LogicalPosition::new(-20.0, -20.0),
        tauri::LogicalSize::new(1.0, 1.0),
    )?;
    let resultat = action(&passagere);
    passagere.close()?;
    resultat
}

pub fn quitter(app: &AppHandle, vers: Option<u32>) {
    let actif = {
        let etat = app.state::<Etat>();
        let i = etat.lire();
        i.onglets
            .actif
            .filter(|id| i.reglages.video_auto && i.interne.is_none() && Some(*id) != vers)
    };
    if let Some(page) = actif.and_then(|id| page(app, id).ok()) {
        let _ = video::detacher(&page, Mode::Depart);
    }
}

// [PAG-13]
pub fn montrer(app: &AppHandle, interne: &str) -> Resultat<()> {
    quitter(app, None);
    app.state::<Etat>().lire().interne = Some(interne.into());
    disposer(app)?;
    if let Some(cadre) = app.get_webview(CADRE) {
        cadre.set_focus()?;
    }
    Ok(())
}

// [PAG-14]
pub fn ecouter_clavier(app: &AppHandle, vue: &Webview) -> Resultat<()> {
    let app = app.clone();
    clavier::ecouter(vue, move |action| {
        let app = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            if let Err(e) = agir(&app, action) {
                eprintln!("R.H.O.M.B. : {e}");
            }
        });
    })?;
    Ok(())
}

// [PAG-15]
fn agir(app: &AppHandle, action: Action) -> Resultat<()> {
    let aller = |id: Option<u32>| match id {
        Some(id) => {
            quitter(app, Some(id));
            activer(app, id)
        }
        None => Ok(()),
    };
    let etat = app.state::<Etat>();
    match action {
        Action::Nouveau => montrer(app, "accueil"),
        Action::Fermer => {
            let visible = {
                let i = etat.lire();
                i.onglets.actif.filter(|_| i.interne.is_none())
            };
            visible.map_or(Ok(()), |id| fermer(app, id))
        }
        Action::Rouvrir => {
            let url = etat
                .lire()
                .onglets
                .rouvrir()
                .and_then(|u| Url::parse(&u).ok());
            match url.filter(|u| matches!(u.scheme(), "http" | "https")) {
                Some(url) => {
                    quitter(app, None);
                    ouvrir(app, url)
                }
                None => Ok(()),
            }
        }
        Action::Adresse => {
            if let Some(cadre) = app.get_webview(CADRE) {
                cadre.set_focus()?;
                app.emit_to(EventTarget::webview(CADRE), "adresse", ())?;
            }
            Ok(())
        }
        Action::Colonne => Ok(app.emit_to(EventTarget::webview(CADRE), "colonne", ())?),
        Action::Favori => Ok(app.emit_to(EventTarget::webview(CADRE), "favori", ())?),
        Action::Historique => {
            montrer(app, "reglages")?;
            Ok(app.emit_to(EventTarget::webview(CADRE), "categorie", "historique")?)
        }
        Action::Voisin(pas) => {
            let id = etat.lire().onglets.voisin(pas);
            aller(id)
        }
        Action::Rang(n) => {
            let id = etat.lire().onglets.rang(n);
            aller(id)
        }
    }
}
