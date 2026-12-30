use crate::erreurs::Resultat;
use crate::reglages::Reglages;
use tauri::Webview;
use url::{Host, Url};

// [PRO-01]
pub fn options(reglages: &Reglages) -> String {
    let mut options = String::from("--disable-features=msWebOOUI,msPdfOOUI");
    if !reglages.smartscreen {
        options.push_str(",msSmartScreenProtection");
    }
    if let Some(proxy) = proxy(&reglages.proxy) {
        options.push_str(&format!(
            " --proxy-server={proxy} --force-webrtc-ip-handling-policy=disable_non_proxied_udp"
        ));
    }
    options
}

// [PRO-03]
pub fn proxy(texte: &str) -> Option<String> {
    let (schema, reste) = texte.trim().split_once("://")?;
    if !["socks5", "http", "https"].contains(&schema) {
        return None;
    }
    let (_, port) = reste.trim_end_matches('/').rsplit_once(':')?;
    let port = port.parse::<u16>().ok().filter(|p| *p > 0)?;
    let url = Url::parse(&format!("http://{reste}")).ok()?;
    if !url.username().is_empty() || url.password().is_some() || url.path() != "/" {
        return None;
    }
    let hote = match url.host()? {
        Host::Domain(d)
            if d.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-') =>
        {
            d.to_owned()
        }
        Host::Domain(_) => return None,
        ip => ip.to_string(),
    };
    Some(format!("{schema}://{hote}:{port}"))
}

// [PRO-02]
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn regler(vue: &Webview, reglages: &Reglages) -> Resultat<()> {
    use crate::pages::CADRE;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Settings4, ICoreWebView2Settings8,
    };
    use windows_core::Interface;

    let (smartscreen, mots, formulaires) = (
        reglages.smartscreen,
        reglages.mots_de_passe && vue.label() != CADRE,
        reglages.formulaires && vue.label() != CADRE,
    );
    sur_le_moteur(vue, move |vue, fini| {
        let fait = unsafe {
            vue.controller()
                .CoreWebView2()
                .and_then(|m| m.Settings())
                .and_then(|r| {
                    r.cast::<ICoreWebView2Settings8>()?
                        .SetIsReputationCheckingRequired(smartscreen)?;
                    let saisie = r.cast::<ICoreWebView2Settings4>()?;
                    saisie.SetIsPasswordAutosaveEnabled(mots)?;
                    saisie.SetIsGeneralAutofillEnabled(formulaires)
                })
        };
        fini(fait);
    })
}

// [PRO-04]
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn effacer(vue: &Webview, mots_de_passe: bool) -> Resultat<()> {
    use webview2_com::ClearBrowsingDataCompletedHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_BROWSING_DATA_KINDS, COREWEBVIEW2_BROWSING_DATA_KINDS_ALL_SITE,
        COREWEBVIEW2_BROWSING_DATA_KINDS_BROWSING_HISTORY,
        COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE,
        COREWEBVIEW2_BROWSING_DATA_KINDS_GENERAL_AUTOFILL,
        COREWEBVIEW2_BROWSING_DATA_KINDS_PASSWORD_AUTOSAVE, ICoreWebView2_13,
        ICoreWebView2Profile2,
    };
    use windows_core::Interface;

    let genres = if mots_de_passe {
        COREWEBVIEW2_BROWSING_DATA_KINDS_PASSWORD_AUTOSAVE.0
            | COREWEBVIEW2_BROWSING_DATA_KINDS_GENERAL_AUTOFILL.0
    } else {
        COREWEBVIEW2_BROWSING_DATA_KINDS_ALL_SITE.0
            | COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE.0
            | COREWEBVIEW2_BROWSING_DATA_KINDS_BROWSING_HISTORY.0
    };
    sur_le_moteur(vue, move |vue, fini| {
        let fini = std::rc::Rc::new(fini);
        let a_la_fin = fini.clone();
        let suite = ClearBrowsingDataCompletedHandler::create(Box::new(move |etat| {
            a_la_fin(etat);
            Ok(())
        }));
        let appel = unsafe {
            vue.controller()
                .CoreWebView2()
                .and_then(|m| m.cast::<ICoreWebView2_13>()?.Profile())
                .and_then(|p| {
                    p.cast::<ICoreWebView2Profile2>()?
                        .ClearBrowsingData(COREWEBVIEW2_BROWSING_DATA_KINDS(genres), &suite)
                })
        };
        if appel.is_err() {
            fini(appel);
        }
    })
}

// [PRO-05]
#[cfg(windows)]
pub type Fin = Box<dyn Fn(windows_core::Result<()>)>;

#[cfg(windows)]
pub fn sur_le_moteur(
    vue: &Webview,
    action: impl FnOnce(tauri::webview::PlatformWebview, Fin) + Send + 'static,
) -> Resultat<()> {
    use crate::erreurs::Erreur;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    let (envoi, retour) = channel();
    vue.with_webview(move |vue| {
        action(
            vue,
            Box::new(move |etat| {
                let _ = envoi.send(etat.map_err(|e| e.to_string()));
            }),
        );
    })?;
    match retour.recv_timeout(Duration::from_secs(20)) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) => Err(Erreur::Systeme(e)),
        Err(_) => Err(Erreur::Systeme("le moteur ne répond pas".into())),
    }
}

#[cfg(not(windows))]
pub fn regler(_vue: &Webview, _reglages: &Reglages) -> Resultat<()> {
    Ok(())
}

#[cfg(not(windows))]
pub fn effacer(_vue: &Webview, _mots_de_passe: bool) -> Resultat<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smartscreen_coupe_seulement_sur_demande() {
        let mut r = Reglages::default();
        assert!(!options(&r).contains("SmartScreen") && !options(&r).contains("proxy"));
        r.smartscreen = false;
        assert!(options(&r).contains("msSmartScreenProtection"));
    }

    #[test]
    fn proxy_verifie() {
        assert_eq!(
            proxy("socks5://127.0.0.1:1080").as_deref(),
            Some("socks5://127.0.0.1:1080")
        );
        assert_eq!(
            proxy(" http://vps.exemple.fr:3128/ ").as_deref(),
            Some("http://vps.exemple.fr:3128")
        );
        assert_eq!(
            proxy("socks5://[::1]:1080").as_deref(),
            Some("socks5://[::1]:1080")
        );
        for faux in [
            "",
            "vps:1080",
            "ftp://a:1",
            "socks5://a",
            "socks5://a:0",
            "socks5://u:p@a:1",
            "socks5://a:1 --no-sandbox",
            "socks5://a --x:1",
            "http://a:1/x",
            "socks5://a:99999",
        ] {
            assert_eq!(proxy(faux), None, "{faux}");
        }
        let r = Reglages {
            proxy: "socks5://127.0.0.1:1080".into(),
            ..Default::default()
        };
        assert!(options(&r).contains("--proxy-server=socks5://127.0.0.1:1080 --force-webrtc"));
    }
}
