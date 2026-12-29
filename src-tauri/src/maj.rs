use crate::erreurs::{Erreur, Resultat};
use crate::pages::{CADRE, Etat};
use crate::protection;
use serde::Serialize;
use std::time::Duration;
use tauri::{AppHandle, Emitter, EventTarget, Manager};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

// [MAJ-01]
#[derive(Debug, Serialize)]
pub struct Reponse {
    actuelle: &'static str,
    nouvelle: Option<String>,
}

fn signee(app: &AppHandle) -> bool {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|u| u.get("pubkey")?.as_str())
        .is_some_and(|c| !c.is_empty())
}

// [MAJ-02]
async fn disponible(app: &AppHandle) -> Resultat<Option<Update>> {
    if !signee(app) {
        return Ok(None);
    }
    let mut verification = app.updater_builder().timeout(Duration::from_secs(20));
    if let Some(proxy) = protection::proxy(&app.state::<Etat>().depart.proxy) {
        let proxy = proxy.replacen("socks5://", "socks5h://", 1);
        verification = verification.proxy(proxy.parse().map_err(|_| Erreur::Format)?);
    }
    let verification = verification.build()?;
    match verification.check().await {
        Ok(reponse) => Ok(reponse),
        Err(Error::ReleaseNotFound) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub async fn chercher(app: &AppHandle) -> Resultat<Reponse> {
    Ok(Reponse {
        actuelle: VERSION,
        nouvelle: disponible(app).await?.map(|m| m.version),
    })
}

// [MAJ-03]
pub async fn installer(app: &AppHandle, avant: impl FnOnce()) -> Resultat<()> {
    let maj = disponible(app)
        .await?
        .ok_or_else(|| Erreur::MiseAJour("R.H.O.M.B. est déjà à jour.".into()))?;
    let (mut recu, mut affiche) = (0_u64, 0);
    let suivi = app.clone();
    let octets = maj
        .download(
            move |morceau, total| {
                recu += morceau as u64;
                let part = total.filter(|t| *t > 0).map_or(0, |t| recu * 100 / t);
                if part != affiche {
                    affiche = part;
                    let _ = suivi.emit_to(EventTarget::webview(CADRE), "maj", part);
                }
            },
            || {},
        )
        .await?;
    avant();
    maj.install(octets)?;
    app.restart()
}
