use crate::erreurs::{Erreur, Resultat};
use crate::pages::Etat;
use crate::protection;
use crate::reglages::ecrire;
use adblock::lists::{FilterSet, ParseOptions};
#[cfg(any(windows, test))]
use adblock::request::Request;
use adblock::resources::{MimeType, PermissionMask, Resource, ResourceType};
use adblock::{Engine, cosmetic_filter_cache::UrlSpecificResources};
use base64::{Engine as _, prelude::BASE64_STANDARD as B64};
use serde::Deserialize;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError, RwLock};
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Manager};
use url::Url;

const HEURE: u64 = 3600;
const TAILLE: usize = 20 * 1024 * 1024;
const CONFIANCE: u8 = 1;

// [BOU-01]
struct Liste {
    nom: &'static str,
    adresse: &'static str,
    heures: u64,
    sure: bool,
}

const fn liste(nom: &'static str, adresse: &'static str, heures: u64, sure: bool) -> Liste {
    Liste {
        nom,
        adresse,
        heures,
        sure,
    }
}

const LISTES: [Liste; 8] = [
    liste(
        "ublock-pubs",
        "uBlockOrigin/uAssetsCDN/main/filters/filters.min.txt",
        24,
        true,
    ),
    liste(
        "ublock-urgences",
        "uBlockOrigin/uAssetsCDN/main/filters/quick-fixes.min.txt",
        6,
        true,
    ),
    liste(
        "ublock-vie-privee",
        "uBlockOrigin/uAssetsCDN/main/filters/privacy.min.txt",
        72,
        true,
    ),
    liste(
        "ublock-dangers",
        "uBlockOrigin/uAssetsCDN/main/filters/badware.min.txt",
        24,
        true,
    ),
    liste(
        "ublock-reparations",
        "uBlockOrigin/uAssetsCDN/main/filters/unbreak.min.txt",
        24,
        true,
    ),
    liste(
        "easylist",
        "uBlockOrigin/uAssetsCDN/main/thirdparties/easylist.txt",
        72,
        false,
    ),
    liste(
        "easyprivacy",
        "uBlockOrigin/uAssetsCDN/main/thirdparties/easyprivacy.txt",
        72,
        false,
    ),
    liste(
        "liste-fr",
        "easylist/listefr/master/liste_fr.txt",
        96,
        false,
    ),
];

// [BOU-02]
#[cfg(any(windows, test))]
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Passe,
    Bloque,
    Remplace { genre: String, contenu: Vec<u8> },
}

pub struct Bouclier {
    dossier: PathBuf,
    moteur: RwLock<Option<Arc<Engine>>>,
    suivi: AtomicBool,
}

impl Bouclier {
    pub fn nouveau(dossier: PathBuf) -> Self {
        Self {
            dossier,
            moteur: RwLock::new(None),
            suivi: AtomicBool::new(false),
        }
    }

    fn moteur(&self) -> Option<Arc<Engine>> {
        self.moteur
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn pret(&self) -> bool {
        self.moteur().is_some()
    }

    // [BOU-03]
    pub fn charger(&self) -> bool {
        let mut filtres = FilterSet::new(false);
        let mut lues = 0;
        for l in &LISTES {
            let Ok(texte) = std::fs::read_to_string(self.fichier(l)) else {
                continue;
            };
            let options = ParseOptions {
                permissions: PermissionMask::from_bits(if l.sure { CONFIANCE } else { 0 }),
                ..Default::default()
            };
            filtres.add_filter_list(preparer(&texte), options);
            lues += 1;
        }
        if lues == 0 {
            return false;
        }
        let mut moteur = Engine::new_with_filter_set(filtres);
        moteur.use_resources(ressources());
        *self.moteur.write().unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(moteur));
        true
    }

    fn fichier(&self, l: &Liste) -> PathBuf {
        self.dossier.join(format!("{}.txt", l.nom))
    }

    fn perimee(&self, l: &Liste) -> bool {
        std::fs::metadata(self.fichier(l))
            .and_then(|m| m.modified())
            .ok()
            .and_then(|m| SystemTime::now().duration_since(m).ok())
            .is_none_or(|age| age > Duration::from_secs(l.heures * HEURE))
    }

    // [BOU-04]
    pub async fn actualiser(&self, client: &reqwest::Client) -> Resultat<usize> {
        let mut neuves = 0;
        for l in LISTES.iter().filter(|l| self.perimee(l)) {
            let adresse = format!("https://raw.githubusercontent.com/{}", l.adresse);
            let Ok(reponse) = client.get(adresse).send().await else {
                continue;
            };
            let Ok(texte) = reponse.error_for_status() else {
                continue;
            };
            let Ok(texte) = texte.text().await else {
                continue;
            };
            if texte.len() < TAILLE && valable(&texte) {
                ecrire(&self.fichier(l), texte.as_bytes())?;
                neuves += 1;
            }
        }
        Ok(neuves)
    }

    // [BOU-05]
    #[cfg(any(windows, test))]
    pub fn juger(&self, adresse: &str, page: &str, genre: &str, methode: &str) -> Verdict {
        let Some(moteur) = self.moteur() else {
            return Verdict::Passe;
        };
        let Ok(requete) = Request::new(adresse, page, genre, methode) else {
            return Verdict::Passe;
        };
        let avis = moteur.check_network_request(&requete);
        if !avis.should_block() {
            return Verdict::Passe;
        }
        avis.redirect
            .as_deref()
            .and_then(decoder)
            .unwrap_or(Verdict::Bloque)
    }

    // [BOU-06]
    #[cfg(any(windows, test))]
    pub fn script(&self, page: &Url) -> Option<String> {
        let hote = serde_json::to_string(page.host_str()?).ok()?;
        let script = self.cosmetique(page)?.injected_script;
        (!script.is_empty()).then(|| {
            format!("(()=>{{if(location.hostname!=={hote})return;const scriptletGlobals={{}};\n{script}\n}})()")
        })
    }

    fn cosmetique(&self, page: &Url) -> Option<UrlSpecificResources> {
        Some(self.moteur()?.url_cosmetic_resources(page.as_str()))
    }

    // [BOU-07]
    pub fn masques(&self, page: &Url) -> Vec<String> {
        self.cosmetique(page)
            .map(|c| c.hide_selectors.into_iter().collect())
            .unwrap_or_default()
    }

    pub fn masques_generiques(
        &self,
        page: &Url,
        classes: &HashSet<String>,
        ids: &HashSet<String>,
    ) -> Vec<String> {
        let (Some(moteur), Some(c)) = (self.moteur(), self.cosmetique(page)) else {
            return Vec::new();
        };
        if c.generichide {
            return Vec::new();
        }
        moteur.hidden_class_id_selectors(classes, ids, &c.exceptions)
    }
}

fn valable(texte: &str) -> bool {
    let debut = texte.trim_start();
    texte.len() > 500 && (debut.starts_with('!') || debut.starts_with("[Adblock"))
}

#[cfg(any(windows, test))]
fn decoder(donnees: &str) -> Option<Verdict> {
    let (genre, contenu) = donnees.strip_prefix("data:")?.split_once(";base64,")?;
    Some(Verdict::Remplace {
        genre: genre.into(),
        contenu: B64.decode(contenu).ok()?,
    })
}

// [BOU-08]
fn condition(texte: &str) -> bool {
    texte.split("||").any(|ou| {
        ou.split("&&").all(|et| {
            let et = et.trim().trim_matches(['(', ')']);
            let (sens, nom) = et.strip_prefix('!').map_or((true, et), |n| (false, n));
            ["ext_ublock", "env_chromium", "cap_user_stylesheet", "true"].contains(&nom.trim())
                == sens
        })
    })
}

fn preparer(texte: &str) -> String {
    let mut sortie = String::with_capacity(texte.len());
    let mut pile: Vec<bool> = Vec::new();
    for ligne in texte.lines() {
        if let Some(c) = ligne.strip_prefix("!#if ") {
            pile.push(condition(c));
        } else if ligne.starts_with("!#else") {
            if let Some(d) = pile.last_mut() {
                *d = !*d;
            }
        } else if ligne.starts_with("!#endif") {
            pile.pop();
        } else if pile.iter().all(|v| *v) {
            sortie.push_str(ligne);
            sortie.push('\n');
        }
    }
    sortie
}

// [BOU-09]
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Brute {
    name: String,
    #[serde(default)]
    aliases: Vec<String>,
    body: String,
    #[serde(default)]
    content_type: String,
    #[serde(default)]
    dependencies: Vec<String>,
}

#[derive(Deserialize)]
struct Brutes {
    scriptlets: Vec<Brute>,
    redirects: Vec<Brute>,
}

fn ressources() -> Vec<Resource> {
    let Ok(brutes) = serde_json::from_str::<Brutes>(include_str!("../blocage/ressources.json"))
    else {
        return Vec::new();
    };
    let scripts = brutes.scripts();
    let remplacements = brutes.redirects.into_iter().map(|b| {
        let genre = b.content_type.trim_end_matches(";base64");
        let deja = b.content_type.ends_with(";base64");
        Resource {
            kind: ResourceType::Mime(MimeType::from(genre)),
            content: if deja { b.body } else { B64.encode(b.body) },
            name: b.name,
            aliases: b.aliases,
            dependencies: Vec::new(),
            permission: PermissionMask::default(),
        }
    });
    scripts.into_iter().chain(remplacements).collect()
}

impl Brutes {
    fn scripts(&self) -> Vec<Resource> {
        self.scriptlets
            .iter()
            .map(|b| {
                let fonction = b.name.ends_with(".fn");
                let sure = b.name.starts_with("trusted-");
                Resource {
                    name: b.name.clone(),
                    aliases: b.aliases.clone(),
                    kind: ResourceType::Mime(if fonction {
                        MimeType::FnJavascript
                    } else {
                        MimeType::ApplicationJavascript
                    }),
                    content: B64.encode(&b.body),
                    dependencies: b.dependencies.clone(),
                    permission: PermissionMask::from_bits(if sure { CONFIANCE } else { 0 }),
                }
            })
            .collect()
    }
}

// [BOU-11]
pub fn demarrer(app: &AppHandle) {
    let etat = app.state::<Etat>();
    if !etat.lire().reglages.pubs {
        return;
    }
    if !etat.bouclier.pret() {
        etat.bouclier.charger();
    }
    if etat.bouclier.suivi.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let etat = app.state::<Etat>();
        loop {
            let proxy = protection::proxy(&etat.depart.proxy);
            if etat.lire().reglages.pubs
                && let Ok(client) = client(proxy)
                && let Ok(neuves) =
                    tauri::async_runtime::block_on(etat.bouclier.actualiser(&client))
                && neuves > 0
            {
                etat.bouclier.charger();
            }
            std::thread::sleep(Duration::from_secs(if etat.bouclier.pret() {
                HEURE
            } else {
                60
            }));
        }
    });
}

// [BOU-10]
fn client(proxy: Option<String>) -> Resultat<reqwest::Client> {
    #[allow(deprecated)]
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        let _ = rustls::crypto::ring::default_provider().install_default();
    }
    let mut client = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .https_only(true);
    if let Some(p) = proxy {
        let p = p.replacen("socks5://", "socks5h://", 1);
        client = client.proxy(reqwest::Proxy::all(p).map_err(|_| Erreur::Format)?);
    }
    client.build().map_err(|e| Erreur::Systeme(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn avec(dossier: &tempfile::TempDir, texte: &str) -> Bouclier {
        let b = Bouclier::nouveau(dossier.path().into());
        assert!(!b.charger());
        std::fs::write(b.fichier(&LISTES[0]), texte).unwrap();
        assert!(b.charger());
        b
    }

    const PAGE: &str = "https://site.fr/article";

    #[test]
    fn bloque_masque_et_remplace() {
        let d = tempfile::tempdir().unwrap();
        let b = avec(
            &d,
            "||pub.com^$third-party\n@@||pub.com/utile.js\n||stat.com/a.js$script,redirect=noop.js\n!#if cap_html_filtering\n||jamais.com^\n!#else\n||toujours.com^\n!#endif\n##.banniere\nsite.fr##.encart\nsite.fr##+js(set-constant, annonce, false)\nautre.fr##+js(trusted-set-constant, x, 1)\n",
        );
        assert_eq!(
            b.juger("https://pub.com/x.js", PAGE, "script", "GET"),
            Verdict::Bloque
        );
        assert_eq!(
            b.juger("https://pub.com/x.js", "https://pub.com/", "script", "GET"),
            Verdict::Passe
        );
        assert_eq!(
            b.juger("https://pub.com/utile.js", PAGE, "script", "GET"),
            Verdict::Passe
        );
        assert_eq!(
            b.juger("https://jamais.com/", PAGE, "image", "GET"),
            Verdict::Passe
        );
        assert_eq!(
            b.juger("https://toujours.com/", PAGE, "image", "GET"),
            Verdict::Bloque
        );
        assert!(matches!(
            b.juger("https://stat.com/a.js", PAGE, "script", "GET"),
            Verdict::Remplace { genre, .. } if genre == "application/javascript"
        ));
        let page = Url::parse(PAGE).unwrap();
        assert_eq!(b.masques(&page), [".encart"]);
        let classes = HashSet::from(["banniere".to_owned()]);
        assert_eq!(
            b.masques_generiques(&page, &classes, &HashSet::new()),
            [".banniere"]
        );
        assert!(b.script(&page).unwrap().contains("setConstant"));
        assert!(
            b.script(&Url::parse("https://ailleurs.fr").unwrap())
                .is_none()
        );
    }

    #[test]
    fn conditions_des_listes() {
        assert!(condition("env_chromium") && condition("!env_firefox && ext_ublock"));
        assert!(!condition("env_mobile") && condition("env_mobile || true"));
        assert!(!valable("<html>") && !valable("! court"));
    }

    #[test]
    #[ignore = "demande le réseau"]
    fn telechargement() {
        let d = tempfile::tempdir().unwrap();
        let b = Bouclier::nouveau(d.path().into());
        let c = client(None).unwrap();
        let neuves = tauri::async_runtime::block_on(b.actualiser(&c)).unwrap();
        assert_eq!(neuves, LISTES.len());
        assert_eq!(tauri::async_runtime::block_on(b.actualiser(&c)).unwrap(), 0);
        assert!(b.charger());
    }

    #[test]
    #[ignore = "demande les vraies listes"]
    fn vraies_listes() {
        let b = Bouclier::nouveau(std::env::var("LISTES").unwrap().into());
        let t = std::time::Instant::now();
        assert!(b.charger());
        println!("chargement {:?}", t.elapsed());
        let t = std::time::Instant::now();
        for _ in 0..1000 {
            b.juger(
                "https://securepubads.g.doubleclick.net/tag/js/gpt.js",
                PAGE,
                "script",
                "GET",
            );
        }
        println!("1000 avis {:?}", t.elapsed());
        for (u, g) in [
            (
                "https://securepubads.g.doubleclick.net/tag/js/gpt.js",
                "script",
            ),
            ("https://www.google-analytics.com/analytics.js", "script"),
            ("https://www.googletagmanager.com/gtag/js?id=G-1", "script"),
            ("https://cdn.jsdelivr.net/npm/vue", "script"),
            ("https://black-lab.fr/style.css", "stylesheet"),
        ] {
            println!(
                "{u} {}",
                match b.juger(u, PAGE, g, "GET") {
                    Verdict::Remplace { genre, contenu } =>
                        format!("remplacé {genre} {}", contenu.len()),
                    v => format!("{v:?}"),
                }
            );
        }
        let p = Url::parse("http://essai.localhost:8931/pubs.html").unwrap();
        let noms = HashSet::from(["ad_banner".to_owned()]);
        assert_eq!(
            b.masques_generiques(&p, &noms, &HashSet::new()),
            [".ad_banner"]
        );
        let y = Url::parse("https://www.youtube.com/watch?v=x").unwrap();
        println!(
            "masques youtube {} article {}",
            b.masques(&y).len(),
            b.masques(&Url::parse(PAGE).unwrap()).len()
        );
        std::fs::write("/tmp/essai-dep/youtube.js", b.script(&y).unwrap()).unwrap();
    }
}
