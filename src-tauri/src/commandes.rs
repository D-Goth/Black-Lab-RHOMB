use crate::adresse;
use crate::bouclier;
use crate::coffre::{self, Compte};
use crate::donnees::{Favori, Visite};
use crate::erreurs::{Erreur, Resultat};
use crate::maj::{self, Reponse};
use crate::pages::{self, CADRE, Compteur, Etat, FENETRE, Instantane, Zone};
use crate::presse;
use crate::proposition::{self, Offre};
use crate::protection;
use crate::reglages::Reglages;
use crate::reprise::{self, Source};
use crate::video::{self, Mode};
use crate::{Place, fond as papier};
use serde::Serialize;
use std::time::Duration;
use tauri::ipc::Response;
use tauri::{AppHandle, Emitter, EventTarget, Manager, Webview};
use zeroize::Zeroizing;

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
        pages::quitter(&app, None);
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
    pages::quitter(&app, Some(id));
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
    pages::montrer(&app, &page)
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
    let avant = std::mem::replace(&mut etat.lire().reglages, reglages.clone());
    pages::annoncer(&app);
    let saisie = |r: &Reglages| (r.smartscreen, r.mots_de_passe, r.formulaires);
    if saisie(&avant) != saisie(&reglages) {
        for vue in app.webviews().values() {
            protection::regler(vue, &reglages)?;
        }
    }
    if reglages.pubs && !avant.pubs {
        bouclier::demarrer(&app);
    }
    Ok((avant.smartscreen != reglages.smartscreen
        && reglages.smartscreen
        && !etat.depart.smartscreen)
        || (avant.proxy != reglages.proxy && etat.depart.proxy != reglages.proxy))
}

// [CMD-10]
#[tauri::command]
pub async fn chercher(webview: Webview) -> Resultat<Reponse> {
    maj::chercher(&garde(&webview)?).await
}

// [CMD-11]
#[tauri::command]
pub async fn mettre_a_jour(webview: Webview) -> Resultat<()> {
    let app = garde(&webview)?;
    maj::installer(&app, || app.state::<Etat>().retenir_maintenant()).await
}

#[tauri::command(async)]
pub fn redemarrer(webview: Webview) -> Resultat<()> {
    let app = garde(&webview)?;
    app.state::<Etat>().retenir_maintenant();
    app.restart()
}

// [CMD-12]
#[tauri::command(async)]
pub fn favoris(webview: Webview) -> Resultat<Vec<Favori>> {
    garde(&webview)?.state::<Etat>().donnees.favoris()
}

// [CMD-13]
#[tauri::command(async)]
pub fn favori(webview: Webview) -> Resultat<bool> {
    let app = garde(&webview)?;
    let id = actif(&app).ok_or(Erreur::Onglet)?;
    let etat = app.state::<Etat>();
    let (titre, url) = {
        let mut i = etat.lire();
        let o = i.onglets.trouver(id).ok_or(Erreur::Onglet)?;
        (o.titre.clone(), o.url.clone())
    };
    etat.donnees.basculer(&titre, &url)
}

#[tauri::command(async)]
pub fn dossier(webview: Webview, titre: String) -> Resultat<()> {
    garde(&webview)?
        .state::<Etat>()
        .donnees
        .creer_dossier(&titre)
}

#[tauri::command(async)]
pub fn retirer(webview: Webview, id: i64) -> Resultat<()> {
    garde(&webview)?.state::<Etat>().donnees.supprimer(id)
}

#[tauri::command(async)]
pub fn ranger(webview: Webview, id: i64, parent: Option<i64>) -> Resultat<()> {
    garde(&webview)?
        .state::<Etat>()
        .donnees
        .deplacer(id, parent)
}

// [CMD-18]
#[tauri::command(async)]
pub fn deployer(webview: Webview, id: i64, remplacer: bool) -> Resultat<()> {
    let app = garde(&webview)?;
    let pages: Vec<(String, String)> = app
        .state::<Etat>()
        .donnees
        .favoris()?
        .into_iter()
        .filter(|f| f.parent == Some(id))
        .filter_map(|f| Some((f.url?, f.titre)))
        .take(100)
        .collect();
    if pages.is_empty() {
        return Err(Erreur::Vide);
    }
    pages::deployer(&app, pages, remplacer)
}

// [CMD-14]
#[tauri::command(async)]
pub fn visites(webview: Webview, texte: String, debut: u32) -> Resultat<Vec<Visite>> {
    garde(&webview)?
        .state::<Etat>()
        .donnees
        .historique(&texte, debut)
}

#[tauri::command(async)]
pub fn oublier(webview: Webview, url: Option<String>) -> Resultat<()> {
    garde(&webview)?
        .state::<Etat>()
        .donnees
        .oublier(url.as_deref())
}

// [CMD-15]
#[tauri::command(async)]
pub fn effacer(webview: Webview, quoi: String) -> Resultat<()> {
    let app = garde(&webview)?;
    match quoi.as_str() {
        "sites" => pages::dans_le_profil(&app, |vue| protection::effacer(vue, false)),
        "saisies" => pages::dans_le_profil(&app, |vue| protection::effacer(vue, true)),
        "historique" => app.state::<Etat>().donnees.oublier(None),
        "coffre" => app.state::<Etat>().coffre.effacer(),
        _ => Err(Erreur::Reglage("rien à effacer")),
    }
}

// [CMD-16]
#[tauri::command(async)]
pub fn sources(webview: Webview) -> Resultat<Vec<Source>> {
    garde(&webview)?;
    Ok(reprise::sources())
}

#[derive(Serialize)]
pub struct Bilan {
    favoris: usize,
    visites: usize,
}

// [CMD-17]
#[tauri::command(async)]
pub fn importer(webview: Webview, cle: String, favoris: bool, visites: bool) -> Resultat<Bilan> {
    let app = garde(&webview)?;
    let source = reprise::sources()
        .into_iter()
        .find(|s| s.cle == cle)
        .ok_or(Erreur::Reglage("ce navigateur est introuvable"))?;
    let donnees = &app.state::<Etat>().donnees;
    Ok(Bilan {
        favoris: if favoris {
            donnees.importer_favoris(&source.nom, &source.favoris()?)?
        } else {
            0
        },
        visites: if visites {
            donnees.importer_visites(&source.visites()?)?
        } else {
            0
        },
    })
}

// [CMD-19]
#[derive(Serialize)]
pub struct Vue {
    existe: bool,
    ouvert: bool,
    site: Option<String>,
    comptes: Vec<Compte>,
}

#[tauri::command(async)]
pub fn coffre(webview: Webview) -> Resultat<Vue> {
    let app = garde(&webview)?;
    let coffre = &app.state::<Etat>().coffre;
    Ok(Vue {
        existe: coffre.existe(),
        ouvert: coffre.ouvert(),
        site: None,
        comptes: coffre.comptes(None),
    })
}

// [CMD-20]
fn surveiller(app: AppHandle, tour: u64) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(20));
            match app.state::<Etat>().coffre.veiller(tour) {
                Some(false) => {}
                Some(true) => {
                    let _ = app.emit_to(EventTarget::webview(CADRE), "coffre", ());
                    return;
                }
                None => return,
            }
        }
    });
}

#[tauri::command(async)]
pub fn coffre_creer(webview: Webview, mot: String) -> Resultat<()> {
    let app = garde(&webview)?;
    let tour = app.state::<Etat>().coffre.creer(&Zeroizing::new(mot))?;
    surveiller(app, tour);
    Ok(())
}

#[tauri::command(async)]
pub fn coffre_ouvrir(webview: Webview, mot: String) -> Resultat<()> {
    let app = garde(&webview)?;
    let tour = app.state::<Etat>().coffre.ouvrir(&Zeroizing::new(mot))?;
    surveiller(app, tour);
    Ok(())
}

#[tauri::command(async)]
pub fn coffre_fermer(webview: Webview) -> Resultat<()> {
    garde(&webview)?.state::<Etat>().coffre.fermer();
    Ok(())
}

// [CMD-21]
#[tauri::command(async)]
pub fn coffre_ajouter(webview: Webview, site: String, compte: String, mot: String) -> Resultat<()> {
    garde(&webview)?
        .state::<Etat>()
        .coffre
        .ajouter(&site, &compte, &Zeroizing::new(mot))
}

#[tauri::command(async)]
pub fn coffre_retirer(webview: Webview, id: u64) -> Resultat<()> {
    garde(&webview)?.state::<Etat>().coffre.retirer(id)
}

#[tauri::command(async)]
pub fn coffre_importer(webview: Webview, texte: String) -> Resultat<coffre::Bilan> {
    garde(&webview)?
        .state::<Etat>()
        .coffre
        .importer(&Zeroizing::new(texte))
}

// [CMD-22]
#[tauri::command(async)]
pub fn coffre_reveler(webview: Webview, id: u64) -> Resultat<String> {
    let mot = garde(&webview)?.state::<Etat>().coffre.mot(id)?;
    Ok(mot.to_string())
}

#[tauri::command(async)]
pub fn coffre_copier(webview: Webview, id: u64) -> Resultat<()> {
    let app = garde(&webview)?;
    let mot = app.state::<Etat>().coffre.mot(id)?;
    let fenetre = app.get_window(FENETRE).ok_or(Erreur::Onglet)?;
    presse::copier(&fenetre, &mot)
}

// [CMD-23]
#[tauri::command(async)]
pub fn coffre_ici(webview: Webview) -> Resultat<Vue> {
    let app = garde(&webview)?;
    let coffre = &app.state::<Etat>().coffre;
    let url = pages::page(&app, actif(&app).ok_or(Erreur::Onglet)?)?.url()?;
    Ok(Vue {
        existe: coffre.existe(),
        ouvert: coffre.ouvert(),
        site: url.host_str().map(Into::into),
        comptes: coffre.comptes(Some(&url)),
    })
}

#[tauri::command(async)]
pub fn coffre_remplir(webview: Webview, id: u64) -> Resultat<String> {
    let app = garde(&webview)?;
    let page = pages::page(&app, actif(&app).ok_or(Erreur::Onglet)?)?;
    let url = page.url()?;
    let (compte, mot) = app.state::<Etat>().coffre.pour_la_page(id, &url)?;
    let script = coffre::script(&url.origin().ascii_serialization(), &compte, &mot)?;
    let reponse: serde_json::Value = serde_json::from_str(&video::evaluer(&page, &script)?)?;
    Ok(reponse["result"]["value"]
        .as_str()
        .unwrap_or("aucun")
        .into())
}

#[tauri::command(async)]
pub fn coffre_changer(webview: Webview, ancien: String, nouveau: String) -> Resultat<()> {
    let (ancien, nouveau) = (Zeroizing::new(ancien), Zeroizing::new(nouveau));
    garde(&webview)?
        .state::<Etat>()
        .coffre
        .changer(&ancien, &nouveau)
}

// [CMD-24]
#[tauri::command(async)]
pub fn proposition(webview: Webview) -> Resultat<Option<Offre>> {
    Ok(proposition::offre(&garde(&webview)?.state::<Etat>()))
}

#[tauri::command(async)]
pub fn proposition_garder(webview: Webview, compte: String) -> Resultat<()> {
    proposition::garder(&garde(&webview)?.state::<Etat>(), &compte)
}

#[tauri::command(async)]
pub fn proposition_oublier(webview: Webview) -> Resultat<()> {
    *garde(&webview)?.state::<Etat>().proposition() = None;
    Ok(())
}

// [CMD-25]
#[derive(Serialize)]
pub struct Etude {
    hote: String,
    pret: bool,
    #[serde(flatten)]
    compteur: Compteur,
}

#[tauri::command(async)]
pub fn bilan(webview: Webview) -> Resultat<Etude> {
    let app = garde(&webview)?;
    let id = actif(&app).ok_or(Erreur::Onglet)?;
    let etat = app.state::<Etat>();
    let url = etat.lire().onglets.adresse(id).ok_or(Erreur::Onglet)?;
    Ok(Etude {
        hote: url.host_str().unwrap_or_default().into(),
        pret: etat.bouclier.pret(),
        compteur: etat.compteur(id),
    })
}
