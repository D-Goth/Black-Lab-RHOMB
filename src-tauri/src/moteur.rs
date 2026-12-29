use crate::erreurs::Resultat;
use crate::reglages::ecrire;
use serde::{Deserialize, Serialize};
use std::path::Path;
use tauri::Webview;

// [MOT-01]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Lance {
    pid: u32,
    naissance: u64,
    options: String,
}

fn precedent(fichier: &Path, options: &str) -> Option<Lance> {
    let lance: Lance = serde_json::from_slice(&std::fs::read(fichier).ok()?).ok()?;
    (lance.options != options).then_some(lance)
}

// [MOT-02]
pub fn libre(fichier: &Path, options: &str) -> bool {
    precedent(fichier, options).is_none_or(|l| systeme::attendre(l.pid, l.naissance))
}

// [MOT-03]
pub fn noter(vue: &Webview, fichier: &Path, options: &str) -> Resultat<()> {
    if let Some((pid, naissance)) = systeme::actuel(vue)? {
        let lance = Lance {
            pid,
            naissance,
            options: options.into(),
        };
        ecrire(fichier, &serde_json::to_vec(&lance)?)?;
    }
    Ok(())
}

pub fn refuser() -> ! {
    systeme::prevenir();
    std::process::exit(1)
}

// [MOT-04]
#[cfg(windows)]
#[allow(unsafe_code)]
mod systeme {
    use crate::erreurs::{Erreur, Resultat};
    use crate::protection::sur_le_moteur;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};
    use tauri::Webview;
    use windows::Win32::Foundation::{FILETIME, HANDLE, WAIT_OBJECT_0};
    use windows::Win32::System::Threading::{
        GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
        WaitForSingleObject,
    };
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MB_OK, MessageBoxW};
    use windows::core::{Owned, w};

    const PATIENCE: u32 = 15_000;

    fn ouvrir(pid: u32) -> Option<(Owned<HANDLE>, u64)> {
        let droits = PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION;
        let processus = unsafe { Owned::new(OpenProcess(droits, false, pid).ok()?) };
        let mut dates = [FILETIME::default(); 4];
        let [creation, fin, noyau, utilisateur] = &mut dates;
        unsafe { GetProcessTimes(*processus, creation, fin, noyau, utilisateur) }.ok()?;
        let naissance =
            u64::from(dates[0].dwHighDateTime) << 32 | u64::from(dates[0].dwLowDateTime);
        Some((processus, naissance))
    }

    pub fn attendre(pid: u32, naissance: u64) -> bool {
        ouvrir(pid).is_none_or(|(processus, vu)| {
            vu != naissance || unsafe { WaitForSingleObject(*processus, PATIENCE) } == WAIT_OBJECT_0
        })
    }

    pub fn actuel(vue: &Webview) -> Resultat<Option<(u32, u64)>> {
        let pid = Arc::new(AtomicU32::new(0));
        let lu = pid.clone();
        sur_le_moteur(vue, move |vue, fini| {
            let mut numero = 0;
            fini(unsafe {
                vue.controller()
                    .CoreWebView2()
                    .and_then(|m| m.BrowserProcessId(&mut numero))
                    .inspect(|()| lu.store(numero, Ordering::SeqCst))
            });
        })?;
        let pid = pid.load(Ordering::SeqCst);
        let (_, naissance) =
            ouvrir(pid).ok_or_else(|| Erreur::Systeme("moteur introuvable".into()))?;
        Ok(Some((pid, naissance)))
    }

    pub fn prevenir() {
        unsafe {
            MessageBoxW(
                None,
                w!(
                    "Vos réglages ont changé, mais R.H.O.M.B. est encore ouvert avec les anciens.\n\nFermez toutes ses fenêtres, puis relancez-le."
                ),
                w!("R.H.O.M.B."),
                MB_OK | MB_ICONWARNING,
            );
        }
    }
}

#[cfg(not(windows))]
mod systeme {
    use crate::erreurs::Resultat;
    use tauri::Webview;

    pub fn attendre(_pid: u32, _naissance: u64) -> bool {
        true
    }

    pub fn actuel(_vue: &Webview) -> Resultat<Option<(u32, u64)>> {
        Ok(None)
    }

    pub fn prevenir() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attend_seulement_si_les_options_changent() {
        let dossier = tempfile::tempdir().unwrap();
        let fichier = dossier.path().join("moteur.json");
        assert!(precedent(&fichier, "a").is_none());
        let lance = Lance {
            pid: 7,
            naissance: 9,
            options: "a".into(),
        };
        std::fs::write(&fichier, serde_json::to_vec(&lance).unwrap()).unwrap();
        assert!(precedent(&fichier, "a").is_none());
        assert_eq!(precedent(&fichier, "b"), Some(lance));
        std::fs::write(&fichier, "{").unwrap();
        assert!(precedent(&fichier, "b").is_none());
    }
}
