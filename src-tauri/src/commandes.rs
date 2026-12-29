use crate::adresse;
use crate::erreurs::{Erreur, Resultat};
use crate::pages::{self, CADRE, Etat, FENETRE, Instantane, Zone};
use crate::protection;
use crate::reglages::Reglages;
use crate::video::{self, Mode};
use crate::{Place, fond as papier};
use tauri::ipc::Response;
use tauri::{AppHandle, Manager, Webview};

// [CMD-01]
fn garde(source: &Webview) -> Resultat<AppHandle> {
    if source.label() == CADRE {
        Ok(source.app_handle().clone())
    } else {
        Err(Erreur::Reservee)
    }
}

fn actif(app: &AppHandle) -> Option<u32> {
    let etat = app.state::<Etat>();
    let i = etat.lire();
    i.onglets.actif.filter(|_| i.interne.is_none())
}

// [CMD-02]
fn quitter_page(app: &AppHandle, vers: Option<u32>) {
    if !app.state::<Etat>().lire().reglages.video_auto {
        return;
    }
    if let Some(id) = actif(app).filter(|id| Some(*id) != vers)
        && let Ok(page) = pages::page(app, id)
    {
        let _ = video::detacher(&page, Mode::Depart);
    }
}

#[tauri::command(async)]
pub fn etat(webview: Webview) -> Resultat<Instantane> {
    Ok(pages::instantane(&garde(&webview)?))
}

// [CMD-03]
#[tauri::command(async)]
pub fn ouvrir(webview: Webview, texte: String) -> Resultat<()> {
    let app = garde(&webview)?;
    let moteur = app.state::<Etat>().lire().reglages.moteur;
    if let Some(url) = adresse::interpreter(&texte, moteur) {
        quitter_page(&app, None);
        pages::ouvrir(&app, url)?;
    }
    Ok(())
}

// [CMD-04]
#[tauri::command(async)]
pub fn naviguer(webview: Webview, texte: String) -> Resultat<()> {
    let app = garde(&webview)?;
    let moteur = app.state::<Etat>().lire().reglages.moteur;
    let Some(url) = adresse::interpreter(&texte, moteur) else {
        return Ok(());
    };
    match actif(&app) {
        Some(id) => Ok(pages::page(&app, id)?.navigate(url)?),
        None => pages::ouvrir(&app, url),
    }
}

#[tauri::command(async)]
pub fn activer(webview: Webview, id: u32) -> Resultat<()> {
    let app = garde(&webview)?;
    quitter_page(&app, Some(id));
    pages::activer(&app, id)
}

#[tauri::command(async)]
pub fn fermer(webview: Webview, id: u32) -> Resultat<()> {
    pages::fermer(&garde(&webview)?, id)
}

#[tauri::command(async)]
pub fn endormir(webview: Webview, id: u32) -> Resultat<()> {
    pages::endormir(&garde(&webview)?, id)
}

#[tauri::command(async)]
pub fn historique(webview: Webview, avant: bool) -> Resultat<()> {
    let app = garde(&webview)?;
    if let Some(id) = actif(&app) {
        let sens = if avant {
            "history.forward()"
        } else {
            "history.back()"
        };
        pages::page(&app, id)?.eval(sens)?;
    }
    Ok(())
}

#[tauri::command(async)]
pub fn recharger(webview: Webview) -> Resultat<()> {
    let app = garde(&webview)?;
    if let Some(id) = actif(&app) {
        pages::page(&app, id)?.reload()?;
    }
    Ok(())
}

// [CMD-05]
#[tauri::command(async)]
pub fn zone(webview: Webview, zone: Zone) -> Resultat<()> {
    let app = garde(&webview)?;
    app.state::<Etat>().lire().zone = zone;
    if let Some(id) = actif(&app)
        && let Ok(page) = pages::page(&app, id)
    {
        page.set_bounds(zone.cadre())?;
    }
    Ok(())
}

// [CMD-06]
#[tauri::command(async)]
pub fn interne(webview: Webview, page: String) -> Resultat<()> {
    let app = garde(&webview)?;
    if !["accueil", "reglages"].contains(&page.as_str()) {
        return Err(Erreur::Reglage("page inconnue"));
    }
    quitter_page(&app, None);
    app.state::<Etat>().lire().interne = Some(page);
    pages::disposer(&app)?;
    Ok(webview.set_focus()?)
}

// [CMD-07]
#[tauri::command(async)]
pub fn video(webview: Webview) -> Resultat<bool> {
    let app = garde(&webview)?;
    let id = actif(&app).ok_or(Erreur::Video)?;
    video::detacher(&pages::page(&app, id)?, Mode::Bouton)
}

// [CMD-08]
#[tauri::command(async)]
pub fn fenetre(webview: Webview, action: String) -> Resultat<()> {
    let app = garde(&webview)?;
    let fenetre = app.get_window(FENETRE).ok_or(Erreur::Onglet)?;
    match action.as_str() {
        "reduire" => fenetre.minimize()?,
        "agrandir" if fenetre.is_maximized()? => fenetre.unmaximize()?,
        "agrandir" => fenetre.maximize()?,
        "fermer" => fenetre.close()?,
        _ => {}
    }
    Ok(())
}

#[tauri::command(async)]
pub fn fond(webview: Webview) -> Resultat<Response> {
    garde(&webview)?;
    let fichier = papier::chemin().ok_or(Erreur::Fond)?;
    Ok(Response::new(papier::reduire(&fichier)?))
}

#[tauri::command(async)]
pub fn place(webview: Webview) -> Resultat<Option<Place>> {
    let app = garde(&webview)?;
    Ok(app.get_window(FENETRE).and_then(|f| Place::de(&f)))
}

#[tauri::command(async)]
pub fn reglages(webview: Webview) -> Resultat<Reglages> {
    Ok(garde(&webview)?.state::<Etat>().lire().reglages.clone())
}

// [CMD-09]
#[tauri::command(async)]
pub fn regler(webview: Webview, reglages: Reglages) -> Resultat<bool> {
    let app = garde(&webview)?;
    let etat = app.state::<Etat>();
    reglages.enregistrer(&etat.fichier)?;
    let voulu = reglages.smartscreen;
    let change = {
        let mut i = etat.lire();
        std::mem::replace(&mut i.reglages, reglages).smartscreen != voulu
    };
    if change {
        for vue in app.webviews().values() {
            protection::regler(vue, voulu)?;
        }
    }
    Ok(change && voulu && !etat.smartscreen_au_depart)
}
