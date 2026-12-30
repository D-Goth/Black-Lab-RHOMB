use crate::erreurs::Resultat;
use crate::pages::Etat;
use serde::Deserialize;
use std::collections::HashSet;
use tauri::{AppHandle, Manager, Webview};
use url::Url;

#[cfg(windows)]
const PAGE: &str = include_str!("page.js");

// [PON-01]
#[derive(Debug, Deserialize)]
#[serde(tag = "genre", rename_all = "lowercase")]
enum Genre {
    Debut,
    Noms {
        classes: HashSet<String>,
        ids: HashSet<String>,
    },
    Evaluer {
        id: String,
        code: String,
    },
    Refuse {
        cmp: String,
    },
    Compte {
        compte: String,
        mot: String,
    },
    Confirme,
    Abandon,
}

#[derive(Debug, Deserialize)]
struct Message {
    url: String,
    haut: bool,
    #[serde(flatten)]
    genre: Genre,
}

// [PON-02]
#[derive(Debug, PartialEq, Eq)]
enum Suite {
    Jouer(String),
    Repondre { id: String, code: String },
}

fn lire(texte: &str) -> Option<(Message, Url)> {
    if texte.len() > 2_000_000 {
        return None;
    }
    let message: Message = serde_json::from_str(texte).ok()?;
    let url = Url::parse(&message.url).ok()?;
    Some((message, url))
}

fn masquer(liste: &[String]) -> Option<Suite> {
    let liste = (!liste.is_empty())
        .then(|| serde_json::to_string(liste))?
        .ok()?;
    Some(Suite::Jouer(format!("masquer({liste})")))
}

// [PON-03]
fn traiter(app: &AppHandle, onglet: u32, texte: &str) -> Vec<Suite> {
    let Some((message, url)) = lire(texte) else {
        return Vec::new();
    };
    let etat = app.state::<Etat>();
    let (pubs, cookies) = {
        let i = etat.lire();
        let libre = i
            .onglets
            .adresse(onglet)
            .is_some_and(|p| i.reglages.exempte(&p));
        (i.reglages.pubs && !libre, i.reglages.cookies && !libre)
    };
    let mut suites = Vec::new();
    match message.genre {
        Genre::Debut => {
            if pubs && message.haut {
                suites.extend(masquer(&etat.bouclier.masques(&url)));
            }
            if cookies {
                suites.extend(
                    crate::consentement::script(url.as_str(), message.haut).map(Suite::Jouer),
                );
            }
        }
        Genre::Noms { classes, ids } if pubs => {
            suites.extend(masquer(
                &etat.bouclier.masques_generiques(&url, &classes, &ids),
            ));
        }
        Genre::Evaluer { id, code } if cookies => suites.push(Suite::Repondre {
            id,
            code: if message.haut { code } else { "false".into() },
        }),
        Genre::Refuse { cmp } => etat.compter(onglet, |c| c.cookies = Some(cmp)),
        Genre::Compte { compte, mot } if message.haut => {
            crate::proposition::recevoir(app, onglet, &url, compte, mot);
        }
        Genre::Confirme if message.haut => crate::proposition::confirmer(app, onglet),
        Genre::Abandon if message.haut => crate::proposition::abandonner(app, onglet),
        _ => {}
    }
    suites
}

// [PON-04]
#[cfg(windows)]
#[allow(unsafe_code)]
mod moteur {
    use super::{PAGE, Suite, traiter};
    use crate::bouclier::Verdict;
    use crate::erreurs::Resultat;
    use crate::pages::Etat;
    use crate::protection::sur_le_moteur;
    use serde_json::{Value, json};
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use tauri::{AppHandle, Manager, Webview};
    use url::Url;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST,
        COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL, ICoreWebView2, ICoreWebView2_22,
        ICoreWebView2Environment, ICoreWebView2WebResourceRequestedEventArgs,
    };
    use webview2_com::{
        CallDevToolsProtocolMethodCompletedHandler, DevToolsProtocolEventReceivedEventHandler,
        NavigationStartingEventHandler, WebResourceRequestedEventHandler, take_pwstr,
    };
    use windows::Win32::UI::Shell::SHCreateMemStream;
    use windows::core::{HSTRING, Interface, PWSTR, Result, w};

    fn cdp(
        moteur: &ICoreWebView2,
        methode: &str,
        options: &Value,
        suite: impl FnOnce(Result<String>) + 'static,
    ) -> Result<()> {
        let retour = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(
            move |etat: Result<()>, texte: String| {
                suite(etat.map(|()| texte));
                Ok(())
            },
        ));
        unsafe {
            moteur.CallDevToolsProtocolMethod(
                &HSTRING::from(methode),
                &HSTRING::from(options.to_string()),
                &retour,
            )
        }
    }

    fn genre(contexte: COREWEBVIEW2_WEB_RESOURCE_CONTEXT) -> &'static str {
        match contexte {
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT => "sub_frame",
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET => "stylesheet",
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => "image",
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA => "media",
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT => "font",
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT => "script",
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST
            | COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH => "xmlhttprequest",
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING => "ping",
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET => "websocket",
            _ => "other",
        }
    }

    // [PON-05]
    fn filtrer(
        app: &AppHandle,
        onglet: u32,
        page: &str,
        env: &ICoreWebView2Environment,
        demande: &ICoreWebView2WebResourceRequestedEventArgs,
    ) -> Result<()> {
        let mut contexte = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
        let (mut adresse, mut methode) = (PWSTR::null(), PWSTR::null());
        let (adresse, methode) = unsafe {
            let requete = demande.Request()?;
            demande.ResourceContext(&mut contexte)?;
            requete.Uri(&mut adresse)?;
            requete.Method(&mut methode)?;
            (take_pwstr(adresse), take_pwstr(methode))
        };
        if !adresse.starts_with("http")
            || adresse == page
            || adresse.split('#').next() == page.split('#').next()
        {
            return Ok(());
        }
        let etat = app.state::<Etat>();
        let (statut, motif, entetes, corps) =
            match etat
                .bouclier
                .juger(&adresse, page, genre(contexte), &methode)
            {
                Verdict::Passe => return Ok(()),
                Verdict::Bloque => (403, w!("Bloque"), String::new(), None),
                Verdict::Remplace { genre, contenu } => (
                    200,
                    w!("OK"),
                    format!("Content-Type: {genre}\r\nAccess-Control-Allow-Origin: *"),
                    Some(contenu),
                ),
            };
        etat.compter(onglet, |c| c.bloques += 1);
        unsafe {
            let flux = corps.and_then(|c| SHCreateMemStream(Some(&c)));
            let reponse = env.CreateWebResourceResponse(
                flux.as_ref(),
                statut,
                motif,
                &HSTRING::from(entetes),
            )?;
            demande.SetResponse(&reponse)
        }
    }

    // [PON-06]
    fn poursuivre(moteur: &ICoreWebView2, contexte: &Value, suite: Suite) -> Result<()> {
        match suite {
            Suite::Jouer(expression) => cdp(
                moteur,
                "Runtime.evaluate",
                &json!({ "expression": expression, "contextId": contexte }),
                |_| {},
            ),
            Suite::Repondre { id, code } => {
                let (retour, contexte) = (moteur.clone(), contexte.clone());
                cdp(
                    moteur,
                    "Runtime.evaluate",
                    &json!({ "expression": code, "awaitPromise": true, "returnByValue": true }),
                    move |reponse| {
                        let valeur = reponse
                            .ok()
                            .and_then(|r| serde_json::from_str::<Value>(&r).ok())
                            .map_or(Value::Null, |r| r["result"]["value"].clone());
                        let message = json!({ "type": "evalResp", "id": id, "result": valeur });
                        let _ = cdp(
                            &retour,
                            "Runtime.evaluate",
                            &json!({
                                "expression": format!("autoconsentReceiveMessage({message})"),
                                "contextId": contexte,
                            }),
                            |_| {},
                        );
                    },
                )
            }
        }
    }

    // [PON-07]
    fn changer_script(
        moteur: &ICoreWebView2,
        ancien: &Rc<RefCell<Option<Value>>>,
        script: Option<String>,
    ) -> Result<()> {
        if let Some(id) = ancien.borrow_mut().take() {
            cdp(
                moteur,
                "Page.removeScriptToEvaluateOnNewDocument",
                &json!({ "identifier": id }),
                |_| {},
            )?;
        }
        let Some(source) = script else {
            return Ok(());
        };
        let garde = ancien.clone();
        cdp(
            moteur,
            "Page.addScriptToEvaluateOnNewDocument",
            &json!({ "source": source }),
            move |reponse| {
                *garde.borrow_mut() = reponse
                    .ok()
                    .and_then(|r| serde_json::from_str::<Value>(&r).ok())
                    .map(|r| r["identifier"].clone());
            },
        )
    }

    fn brancher(
        app: &AppHandle,
        onglet: u32,
        env: &ICoreWebView2Environment,
        moteur: &ICoreWebView2,
        fini: impl FnOnce(Result<()>) + 'static,
    ) -> Result<()> {
        let page = Rc::new(RefCell::new(String::new()));
        let actif = Rc::new(Cell::new(false));
        let script = Rc::new(RefCell::new(None));
        let mut jeton = 0;
        unsafe {
            if let Ok(recent) = moteur.cast::<ICoreWebView2_22>() {
                recent.AddWebResourceRequestedFilterWithRequestSourceKinds(
                    w!("*"),
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
                    COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
                )?;
            } else {
                moteur.AddWebResourceRequestedFilter(
                    w!("*"),
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
                )?;
            }
        }

        let (ici, marche, pour_filtre, atelier) =
            (page.clone(), actif.clone(), app.clone(), env.clone());
        let filtre =
            WebResourceRequestedEventHandler::create(Box::new(move |_, demande| match demande {
                Some(d) if marche.get() => {
                    let page = ici.borrow().clone();
                    filtrer(&pour_filtre, onglet, &page, &atelier, &d)
                }
                _ => Ok(()),
            }));
        unsafe { moteur.add_WebResourceRequested(&filtre, &mut jeton)? };

        let pour_depart = app.clone();
        let depart = NavigationStartingEventHandler::create(Box::new(move |vue, evenement| {
            let (Some(vue), Some(evenement)) = (vue, evenement) else {
                return Ok(());
            };
            let mut adresse = PWSTR::null();
            let adresse = unsafe {
                evenement.Uri(&mut adresse)?;
                take_pwstr(adresse)
            };
            let etat = pour_depart.state::<Etat>();
            let url = Url::parse(&adresse).ok();
            let protege = url.as_ref().is_some_and(|u| {
                let i = etat.lire();
                i.reglages.pubs && !i.reglages.exempte(u)
            });
            actif.set(protege);
            page.replace(adresse);
            etat.compter(onglet, |c| *c = Default::default());
            let injecte = url
                .filter(|_| protege)
                .and_then(|u| etat.bouclier.script(&u));
            changer_script(&vue, &script, injecte)
        }));
        unsafe { moteur.add_NavigationStarting(&depart, &mut jeton)? };

        let (pour_message, premiere) = (app.clone(), Cell::new(true));
        let messages =
            DevToolsProtocolEventReceivedEventHandler::create(Box::new(move |vue, evenement| {
                let (Some(vue), Some(evenement)) = (vue, evenement) else {
                    return Ok(());
                };
                let mut texte = PWSTR::null();
                let texte = unsafe {
                    evenement.ParameterObjectAsJson(&mut texte)?;
                    take_pwstr(texte)
                };
                let Ok(recu) = serde_json::from_str::<Value>(&texte) else {
                    return Ok(());
                };
                if recu["name"] != "rhombe" {
                    return Ok(());
                }
                if premiere.replace(false) {
                    cdp(&vue, "Page.resetNavigationHistory", &json!({}), |_| {})?;
                }
                let contenu = recu["payload"].as_str().unwrap_or_default();
                for suite in traiter(&pour_message, onglet, contenu) {
                    poursuivre(&vue, &recu["executionContextId"], suite)?;
                }
                Ok(())
            }));
        unsafe {
            moteur
                .GetDevToolsProtocolEventReceiver(w!("Runtime.bindingCalled"))?
                .add_DevToolsProtocolEventReceived(&messages, &mut jeton)?;
        }

        cdp(moteur, "Page.enable", &json!({}), |_| {})?;
        cdp(moteur, "Runtime.enable", &json!({}), |_| {})?;
        cdp(
            moteur,
            "Runtime.addBinding",
            &json!({ "name": "rhombe", "executionContextName": "rhomb" }),
            |_| {},
        )?;
        cdp(
            moteur,
            "Page.addScriptToEvaluateOnNewDocument",
            &json!({ "source": PAGE, "worldName": "rhomb" }),
            move |reponse| fini(reponse.map(|_| ())),
        )
    }

    pub fn installer(app: &AppHandle, onglet: u32, vue: &Webview) -> Resultat<()> {
        let app = app.clone();
        sur_le_moteur(vue, move |vue, fini| {
            let fini = Rc::new(fini);
            let a_la_fin = fini.clone();
            let etat = unsafe { vue.controller().CoreWebView2() }.and_then(|moteur| {
                brancher(&app, onglet, &vue.environment(), &moteur, move |r| {
                    a_la_fin(r);
                })
            });
            if etat.is_err() {
                fini(etat);
            }
        })
    }
}

#[cfg(windows)]
pub use moteur::installer;

#[cfg(not(windows))]
pub fn installer(app: &AppHandle, onglet: u32, _vue: &Webview) -> Resultat<()> {
    let _ = traiter(app, onglet, "");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_lus() {
        let base = r#""url":"https://a.fr/","haut":true"#;
        for (texte, bon) in [
            (format!(r#"{{{base},"genre":"debut"}}"#), true),
            (
                format!(r#"{{{base},"genre":"noms","classes":["a"],"ids":[]}}"#),
                true,
            ),
            (
                format!(r#"{{{base},"genre":"compte","compte":"x","mot":"y"}}"#),
                true,
            ),
            (format!(r#"{{{base},"genre":"inconnu"}}"#), false),
            (r#"{"genre":"debut"}"#.into(), false),
        ] {
            assert_eq!(lire(&texte).is_some(), bon, "{texte}");
        }
        assert_eq!(masquer(&[]), None);
        assert_eq!(
            masquer(&["a\"b".into()]),
            Some(Suite::Jouer(r#"masquer(["a\"b"])"#.into()))
        );
    }
}
