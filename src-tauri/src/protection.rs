use crate::erreurs::Resultat;
use tauri::Webview;

// [PRO-01]
pub fn options(smartscreen: bool) -> &'static str {
    if smartscreen {
        "--disable-features=msWebOOUI,msPdfOOUI"
    } else {
        "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection"
    }
}

// [PRO-02]
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn regler(vue: &Webview, smartscreen: bool) -> Resultat<()> {
    use crate::erreurs::Erreur;
    use std::sync::mpsc::channel;
    use std::time::Duration;
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings8;
    use windows_core::Interface;

    let (envoi, retour) = channel();
    vue.with_webview(move |vue| {
        let fait = unsafe {
            vue.controller()
                .CoreWebView2()
                .and_then(|m| m.Settings())
                .and_then(|r| r.cast::<ICoreWebView2Settings8>())
                .and_then(|r| r.SetIsReputationCheckingRequired(smartscreen))
        };
        let _ = envoi.send(fait.map_err(|e| e.to_string()));
    })?;
    match retour.recv_timeout(Duration::from_secs(5)) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) => Err(Erreur::Systeme(e)),
        Err(_) => Err(Erreur::Systeme("le moteur ne répond pas".into())),
    }
}

#[cfg(not(windows))]
pub fn regler(_vue: &Webview, _smartscreen: bool) -> Resultat<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::options;

    #[test]
    fn coupe_seulement_sur_demande() {
        assert!(!options(true).contains("SmartScreen"));
        assert!(options(false).contains("msSmartScreenProtection"));
    }
}
