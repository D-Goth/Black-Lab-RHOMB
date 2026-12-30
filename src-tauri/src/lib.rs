mod adresse;
mod bouclier;
mod clavier;
mod coffre;
mod commandes;
mod consentement;
mod donnees;
mod erreurs;
mod fond;
mod maj;
mod moteur;
mod onglets;
mod pages;
mod pont;
mod presse;
mod proposition;
mod protection;
mod reglages;
mod reprise;
mod session;
mod video;

use pages::{CADRE, Etat, FENETRE};
use serde::Serialize;
use tauri::webview::WebviewBuilder;
use tauri::window::WindowBuilder;
use tauri::{
    App, AppHandle, Emitter, EventTarget, LogicalPosition, LogicalSize, Manager, WebviewUrl,
    Window, WindowEvent,
};

const LARGEUR: f64 = 1360.0;
const HAUTEUR: f64 = 840.0;

// [APP-01]
#[derive(Clone, Serialize)]
pub struct Place {
    x: f64,
    y: f64,
    largeur: f64,
    hauteur: f64,
    agrandie: bool,
}

impl Place {
    fn de(fenetre: &Window) -> Option<Self> {
        let ecran = fenetre.current_monitor().ok()??;
        let echelle = ecran.scale_factor();
        let coin = fenetre.inner_position().ok()?;
        Some(Self {
            x: f64::from(coin.x - ecran.position().x) / echelle,
            y: f64::from(coin.y - ecran.position().y) / echelle,
            largeur: f64::from(ecran.size().width) / echelle,
            hauteur: f64::from(ecran.size().height) / echelle,
            agrandie: fenetre.is_maximized().unwrap_or(false),
        })
    }
}

// [APP-02]
fn installer(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let dossier = app.path().app_config_dir()?;
    let etat = Etat::nouveau(dossier.join("reglages.json"))?;
    let options = etat.moteur.clone();
    app.manage(etat);
    let trace = dossier.join("moteur.json");
    if !moteur::libre(&trace, &options) {
        moteur::refuser();
    }
    let (largeur, hauteur) = app.primary_monitor()?.map_or((LARGEUR, HAUTEUR), |e| {
        let ecran = e.work_area().size.to_logical::<f64>(e.scale_factor());
        (
            LARGEUR.min(ecran.width * 0.92),
            HAUTEUR.min(ecran.height * 0.92),
        )
    });
    let fenetre = WindowBuilder::new(app, FENETRE)
        .title("R.H.O.M.B.")
        .inner_size(largeur, hauteur)
        .min_inner_size(760.0, 480.0)
        .center()
        .decorations(false)
        .shadow(true)
        .build()?;
    let cadre = WebviewBuilder::new(CADRE, WebviewUrl::App("index.html".into()))
        .additional_browser_args(&options)
        .incognito(true)
        .disable_drag_drop_handler()
        .auto_resize()
        .on_navigation(|url| url.scheme() == "tauri" || url.host_str() == Some("tauri.localhost"));
    let taille = fenetre
        .inner_size()?
        .to_logical::<f64>(fenetre.scale_factor()?);
    let vue = fenetre.add_child(
        cadre,
        LogicalPosition::new(0.0, 0.0),
        LogicalSize::new(taille.width, taille.height),
    )?;
    let poignee = app.handle().clone();
    pages::ecouter_clavier(&poignee, &vue)?;
    let interface = vue.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let reglages = poignee.state::<Etat>().depart.clone();
        if let Err(e) = protection::regler(&interface, &reglages) {
            eprintln!("R.H.O.M.B. : {e}");
        }
        if let Err(e) = moteur::noter(&interface, &trace, &options) {
            eprintln!("R.H.O.M.B. : {e}");
        }
        bouclier::demarrer(&poignee);
        ouvrir_demandees(poignee);
    });
    Ok(())
}

// [APP-03]
fn ouvrir_demandees(app: AppHandle) {
    let moteur = app.state::<Etat>().lire().reglages.moteur;
    let mut ouvert = false;
    for texte in std::env::args()
        .skip(1)
        .filter(|a| !a.starts_with('-'))
        .take(20)
    {
        if let Some(url) = adresse::interpreter(&texte, moteur) {
            ouvert = true;
            if let Err(e) = pages::ouvrir(&app, url) {
                eprintln!("R.H.O.M.B. : {e}");
            }
        }
    }
    let actif = app.state::<Etat>().lire().onglets.actif;
    if let Some(id) = actif.filter(|_| !ouvert)
        && let Err(e) = pages::activer(&app, id)
    {
        eprintln!("R.H.O.M.B. : {e}");
    }
}

pub fn lancer() -> tauri::Result<()> {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(installer)
        .on_window_event(|fenetre, evenement| {
            if matches!(evenement, WindowEvent::CloseRequested { .. }) {
                fenetre.state::<Etat>().retenir_maintenant();
            }
            if matches!(evenement, WindowEvent::Moved(_) | WindowEvent::Resized(_))
                && let Some(place) = Place::de(fenetre)
            {
                let _ = fenetre.emit_to(EventTarget::webview(CADRE), "place", place);
            }
        })
        .invoke_handler(tauri::generate_handler![
            commandes::etat,
            commandes::ouvrir,
            commandes::activer,
            commandes::fermer,
            commandes::naviguer,
            commandes::historique,
            commandes::recharger,
            commandes::endormir,
            commandes::zone,
            commandes::interne,
            commandes::video,
            commandes::fenetre,
            commandes::fond,
            commandes::place,
            commandes::reglages,
            commandes::regler,
            commandes::chercher,
            commandes::mettre_a_jour,
            commandes::redemarrer,
            commandes::favoris,
            commandes::favori,
            commandes::dossier,
            commandes::retirer,
            commandes::ranger,
            commandes::deployer,
            commandes::visites,
            commandes::oublier,
            commandes::effacer,
            commandes::sources,
            commandes::importer,
            commandes::coffre,
            commandes::coffre_creer,
            commandes::coffre_ouvrir,
            commandes::coffre_fermer,
            commandes::coffre_ajouter,
            commandes::coffre_retirer,
            commandes::coffre_reveler,
            commandes::coffre_copier,
            commandes::coffre_importer,
            commandes::coffre_ici,
            commandes::coffre_remplir,
            commandes::coffre_changer,
            commandes::proposition,
            commandes::proposition_garder,
            commandes::proposition_oublier,
            commandes::bilan,
        ])
        .run(tauri::generate_context!())
}
