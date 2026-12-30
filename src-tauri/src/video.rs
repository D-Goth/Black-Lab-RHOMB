use crate::erreurs::{Erreur, Resultat};
use tauri::Webview;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Bouton,
    Depart,
}

// [VID-01]
fn script(mode: Mode) -> String {
    let depart = mode == Mode::Depart;
    format!(
        "(async()=>{{const auto={depart};\
         if(document.pictureInPictureElement){{if(!auto)await document.exitPictureInPicture();return'fin'}}\
         const v=[...document.querySelectorAll('video')]\
         .filter(v=>v.readyState>0&&!v.disablePictureInPicture&&(!auto||(!v.paused&&!v.muted)))\
         .sort((a,b)=>b.clientWidth*b.clientHeight-a.clientWidth*a.clientHeight)[0];\
         if(!v)return'aucune';await v.requestPictureInPicture();return'debut'}})()"
    )
}

// [VID-02]
fn lire(reponse: &str) -> Resultat<bool> {
    let json: serde_json::Value = serde_json::from_str(reponse)?;
    match json["result"]["value"].as_str() {
        Some("debut") => Ok(true),
        Some("fin") => Ok(false),
        Some("aucune") => Err(Erreur::Video),
        _ => Err(Erreur::Systeme(
            json["exceptionDetails"]["exception"]["description"]
                .as_str()
                .unwrap_or("réponse inattendue du moteur")
                .chars()
                .take(200)
                .collect(),
        )),
    }
}

// [VID-03]
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn evaluer(page: &Webview, expression: &str) -> Resultat<String> {
    use std::sync::mpsc::channel;
    use std::time::Duration;
    use webview2_com::CallDevToolsProtocolMethodCompletedHandler;
    use windows_core::HSTRING;

    let options = serde_json::json!({
        "expression": expression,
        "userGesture": true,
        "awaitPromise": true,
        "returnByValue": true,
    })
    .to_string();
    let (envoi, retour) = channel();
    page.with_webview(move |vue| {
        let echec = envoi.clone();
        let suite = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(
            move |etat: windows_core::Result<()>, json: String| {
                let _ = envoi.send(etat.map(|()| json).map_err(|e| e.to_string()));
                Ok(())
            },
        ));
        let appel = unsafe {
            vue.controller().CoreWebView2().and_then(|moteur| {
                moteur.CallDevToolsProtocolMethod(
                    &HSTRING::from("Runtime.evaluate"),
                    &HSTRING::from(options),
                    &suite,
                )
            })
        };
        if let Err(e) = appel {
            let _ = echec.send(Err(e.to_string()));
        }
    })?;
    match retour.recv_timeout(Duration::from_secs(5)) {
        Ok(Ok(json)) => Ok(json),
        Ok(Err(e)) => Err(Erreur::Systeme(e)),
        Err(_) => Err(Erreur::Systeme("la page ne répond pas".into())),
    }
}

#[cfg(not(windows))]
pub fn evaluer(_page: &Webview, _expression: &str) -> Resultat<String> {
    Err(Erreur::Systeme("disponible sous Windows seulement".into()))
}

pub fn detacher(page: &Webview, mode: Mode) -> Resultat<bool> {
    lire(&evaluer(page, &script(mode))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reponses() {
        assert!(lire(r#"{"result":{"type":"string","value":"debut"}}"#).unwrap());
        assert!(!lire(r#"{"result":{"type":"string","value":"fin"}}"#).unwrap());
        assert!(matches!(
            lire(r#"{"result":{"value":"aucune"}}"#),
            Err(Erreur::Video)
        ));
        let refus =
            r#"{"result":{},"exceptionDetails":{"exception":{"description":"NotAllowedError"}}}"#;
        assert!(
            lire(refus)
                .unwrap_err()
                .to_string()
                .contains("NotAllowedError")
        );
        assert!(script(Mode::Depart).contains("auto=true"));
    }
}
