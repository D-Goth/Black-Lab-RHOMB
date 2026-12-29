use serde::{Deserialize, Serialize};
use url::{Host, Url};

// [ADR-01]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Moteur {
    #[default]
    Duckduckgo,
    Qwant,
    Startpage,
    Google,
}

impl Moteur {
    fn recherche(self, texte: &str) -> Option<Url> {
        let (base, cle) = match self {
            Self::Duckduckgo => ("https://duckduckgo.com/", "q"),
            Self::Qwant => ("https://www.qwant.com/", "q"),
            Self::Startpage => ("https://www.startpage.com/sp/search", "query"),
            Self::Google => ("https://www.google.com/search", "q"),
        };
        Url::parse_with_params(base, [(cle, texte)]).ok()
    }
}

// [ADR-02]
pub fn permise(url: &Url) -> bool {
    match url.scheme() {
        "http" | "https" => !matches!(url.host(), Some(Host::Domain(d))
            if ["tauri.localhost", "ipc.localhost", "asset.localhost"].contains(&d.trim_end_matches('.'))),
        "about" => url.path() == "blank" || url.path() == "srcdoc",
        "blob" => true,
        _ => false,
    }
}

// [ADR-03]
pub fn interpreter(texte: &str, moteur: Moteur) -> Option<Url> {
    let texte = texte.trim();
    if texte.is_empty() {
        return None;
    }
    if texte.contains("://") {
        if let Ok(url) = Url::parse(texte)
            && matches!(url.scheme(), "http" | "https")
            && permise(&url)
        {
            return Some(url);
        }
        return moteur.recherche(texte);
    }
    let hote = texte.split(['/', '?', '#']).next().unwrap_or_default();
    if !texte.contains(char::is_whitespace) && ressemble_a_un_site(hote) {
        let schema = if locale(hote) { "http" } else { "https" };
        if let Ok(url) = Url::parse(&format!("{schema}://{texte}"))
            && permise(&url)
        {
            return Some(url);
        }
    }
    moteur.recherche(texte)
}

fn sans_port(hote: &str) -> &str {
    match hote.rsplit_once(':') {
        Some((nom, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => nom,
        _ => hote,
    }
}

fn locale(hote: &str) -> bool {
    let nom = sans_port(hote);
    nom.eq_ignore_ascii_case("localhost") || nom.parse::<std::net::Ipv4Addr>().is_ok()
}

fn ressemble_a_un_site(hote: &str) -> bool {
    let nom = sans_port(hote);
    if hote.contains('@') || nom.contains(':') {
        return false;
    }
    locale(hote)
        || nom.rsplit_once('.').is_some_and(|(debut, fin)| {
            !debut.is_empty() && fin.chars().count() >= 2 && fin.chars().all(char::is_alphabetic)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn va(texte: &str) -> String {
        interpreter(texte, Moteur::Duckduckgo).unwrap().to_string()
    }

    #[test]
    fn sites() {
        assert_eq!(va("black-lab.fr"), "https://black-lab.fr/");
        assert_eq!(va(" https://a.b/c?d=1#e "), "https://a.b/c?d=1#e");
        assert_eq!(va("localhost:8080/x"), "http://localhost:8080/x");
        assert_eq!(va("192.168.1.10"), "http://192.168.1.10/");
    }

    #[test]
    fn recherches() {
        for texte in [
            "rust tauri",
            "warframe",
            "3.14",
            "nom@site.fr",
            "c'est quoi un .fr ?",
        ] {
            assert!(
                va(texte).starts_with("https://duckduckgo.com/?q="),
                "{texte}"
            );
        }
        assert!(interpreter("  ", Moteur::Google).is_none());
    }

    #[test]
    fn schemas_dangereux() {
        for texte in [
            "javascript:alert(1)",
            "file:///C:/Windows",
            "http://tauri.localhost/",
            "https://TAURI.localhost./",
            "data:text/html,x",
        ] {
            assert!(
                va(texte).starts_with("https://duckduckgo.com/?q="),
                "{texte}"
            );
        }
        assert!(!permise(
            &Url::parse("http://ipc.localhost/ouvrir").unwrap()
        ));
        assert!(!permise(&Url::parse("file:///etc/passwd").unwrap()));
        assert!(permise(&Url::parse("about:blank").unwrap()));
    }
}
