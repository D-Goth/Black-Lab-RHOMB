use crate::erreurs::{Erreur, Resultat};
use crate::reglages::ecrire;
use argon2::{Algorithm, Argon2, Params, Version};
use base64::{Engine, prelude::BASE64_STANDARD as B64};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use url::Url;
use zeroize::{Zeroize, Zeroizing};

const MEMOIRE: u32 = 64 * 1024;
const PASSES: u32 = 3;
const REPOS: Duration = Duration::from_secs(15 * 60);
const TAILLE_CSV: usize = 20 * 1024 * 1024;
const LONGUEUR: usize = 12;
const TROP_COURT: &str = "le mot de passe principal doit avoir au moins 12 caractères";

// [COF-01]
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Fiche {
    id: u64,
    site: String,
    compte: String,
    mot: String,
}

impl Drop for Fiche {
    fn drop(&mut self) {
        self.mot.zeroize();
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Compte {
    pub id: u64,
    pub site: String,
    pub compte: String,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Bilan {
    pub ajoutes: usize,
    pub presents: usize,
    pub differents: usize,
    pub ignores: usize,
}

// [COF-02]
#[derive(Serialize, Deserialize)]
struct Fichier {
    version: u32,
    memoire: u32,
    passes: u32,
    sel: String,
    nonce: String,
    donnees: String,
}

struct Ouvert {
    cle: Zeroizing<[u8; 32]>,
    sel: [u8; 16],
    memoire: u32,
    passes: u32,
    nonce: String,
    fiches: Vec<Fiche>,
    touche: Instant,
    tour: u64,
}

pub struct Coffre {
    fichier: PathBuf,
    ouvert: Mutex<Option<Ouvert>>,
}

fn hasard<const N: usize>() -> Resultat<[u8; N]> {
    let mut octets = [0; N];
    getrandom::fill(&mut octets).map_err(|e| Erreur::Systeme(e.to_string()))?;
    Ok(octets)
}

fn octets<const N: usize>(texte: &str) -> Resultat<[u8; N]> {
    B64.decode(texte)
        .ok()
        .and_then(|v| v.try_into().ok())
        .ok_or(Erreur::Coffre)
}

// [COF-03]
fn deriver(mot: &str, sel: &[u8; 16], memoire: u32, passes: u32) -> Resultat<Zeroizing<[u8; 32]>> {
    if memoire > 1024 * 1024 || passes > 20 {
        return Err(Erreur::Coffre);
    }
    let reglage = Params::new(memoire, passes, 1, Some(32)).map_err(|_| Erreur::Coffre)?;
    let mut cle = Zeroizing::new([0; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, reglage)
        .hash_password_into(mot.as_bytes(), sel, cle.as_mut_slice())
        .map_err(|_| Erreur::Coffre)?;
    Ok(cle)
}

fn entete(memoire: u32, passes: u32, sel: &str) -> String {
    format!("rhomb-coffre-1/{memoire}/{passes}/{sel}")
}

// [COF-04]
impl Ouvert {
    fn sceller(&self, fiches: &[Fiche]) -> Resultat<Fichier> {
        let nonce = hasard::<24>()?;
        let sel = B64.encode(self.sel);
        let clair = Zeroizing::new(serde_json::to_vec(fiches)?);
        let donnees = XChaCha20Poly1305::new(&Key::from(*self.cle))
            .encrypt(
                &XNonce::from(nonce),
                Payload {
                    msg: &clair,
                    aad: entete(self.memoire, self.passes, &sel).as_bytes(),
                },
            )
            .map_err(|_| Erreur::Coffre)?;
        Ok(Fichier {
            version: 1,
            memoire: self.memoire,
            passes: self.passes,
            nonce: B64.encode(nonce),
            donnees: B64.encode(donnees),
            sel,
        })
    }
}

impl Coffre {
    pub fn nouveau(fichier: PathBuf) -> Self {
        Self {
            fichier,
            ouvert: Mutex::new(None),
        }
    }

    fn garde(&self) -> MutexGuard<'_, Option<Ouvert>> {
        self.ouvert.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn existe(&self) -> bool {
        self.fichier.is_file()
    }

    fn lire(&self) -> Resultat<Fichier> {
        serde_json::from_slice(&std::fs::read(&self.fichier)?).map_err(|_| Erreur::Coffre)
    }

    // [COF-05]
    pub fn creer(&self, mot: &str) -> Resultat<u64> {
        if self.existe() {
            return Err(Erreur::Reglage("un coffre existe déjà"));
        }
        if mot.chars().count() < LONGUEUR {
            return Err(Erreur::Reglage(TROP_COURT));
        }
        let sel = hasard()?;
        let mut ouvert = Ouvert {
            cle: deriver(mot, &sel, MEMOIRE, PASSES)?,
            sel,
            memoire: MEMOIRE,
            passes: PASSES,
            nonce: String::new(),
            fiches: Vec::new(),
            touche: Instant::now(),
            tour: 0,
        };
        let fichier = ouvert.sceller(&[])?;
        ecrire(&self.fichier, &serde_json::to_vec(&fichier)?)?;
        ouvert.nonce = fichier.nonce;
        Ok(self.installer(ouvert))
    }

    pub fn ouvrir(&self, mot: &str) -> Resultat<u64> {
        let f = self.lire()?;
        if f.version != 1 {
            return Err(Erreur::Coffre);
        }
        let sel = octets(&f.sel)?;
        let cle = deriver(mot, &sel, f.memoire, f.passes)?;
        let donnees = B64.decode(&f.donnees).map_err(|_| Erreur::Coffre)?;
        let clair = XChaCha20Poly1305::new(&Key::from(*cle))
            .decrypt(
                &XNonce::from(octets::<24>(&f.nonce)?),
                Payload {
                    msg: &donnees,
                    aad: entete(f.memoire, f.passes, &f.sel).as_bytes(),
                },
            )
            .map(Zeroizing::new)
            .map_err(|_| Erreur::Coffre)?;
        let fiches = serde_json::from_slice(&clair).map_err(|_| Erreur::Coffre)?;
        Ok(self.installer(Ouvert {
            cle,
            sel,
            memoire: f.memoire,
            passes: f.passes,
            nonce: f.nonce,
            fiches,
            touche: Instant::now(),
            tour: 0,
        }))
    }

    fn installer(&self, mut ouvert: Ouvert) -> u64 {
        let mut garde = self.garde();
        ouvert.tour = u64::from_le_bytes(hasard().unwrap_or_default());
        let tour = ouvert.tour;
        *garde = Some(ouvert);
        tour
    }

    pub fn fermer(&self) {
        *self.garde() = None;
    }

    // [COF-06]
    pub fn veiller(&self, tour: u64) -> Option<bool> {
        let mut garde = self.garde();
        let ouvert = garde.as_ref().filter(|o| o.tour == tour)?;
        let fini = ouvert.touche.elapsed() >= REPOS;
        if fini {
            *garde = None;
        }
        Some(fini)
    }

    pub fn effacer(&self) -> Resultat<()> {
        self.fermer();
        if self.existe() {
            std::fs::remove_file(&self.fichier)?;
        }
        Ok(())
    }

    fn consulter<T>(&self, action: impl FnOnce(&[Fiche]) -> Resultat<T>) -> Resultat<T> {
        let mut garde = self.garde();
        let ouvert = garde.as_mut().ok_or(Erreur::Ferme)?;
        ouvert.touche = Instant::now();
        action(&ouvert.fiches)
    }

    // [COF-07]
    fn modifier<T>(&self, action: impl FnOnce(&mut Vec<Fiche>) -> Resultat<T>) -> Resultat<T> {
        let mut garde = self.garde();
        let ouvert = garde.as_mut().ok_or(Erreur::Ferme)?;
        if self.lire()?.nonce != ouvert.nonce {
            return Err(Erreur::Perime);
        }
        let mut fiches = ouvert.fiches.clone();
        let resultat = action(&mut fiches)?;
        let fichier = ouvert.sceller(&fiches)?;
        ecrire(&self.fichier, &serde_json::to_vec(&fichier)?)?;
        ouvert.nonce = fichier.nonce;
        ouvert.fiches = fiches;
        ouvert.touche = Instant::now();
        Ok(resultat)
    }

    pub fn ouvert(&self) -> bool {
        self.garde().is_some()
    }

    pub fn comptes(&self, page: Option<&Url>) -> Vec<Compte> {
        let garde = self.garde();
        let mut liste: Vec<Compte> = garde
            .iter()
            .flat_map(|o| &o.fiches)
            .filter(|f| page.is_none_or(|p| correspond(&f.site, p)))
            .map(|f| Compte {
                id: f.id,
                site: f.site.clone(),
                compte: f.compte.clone(),
            })
            .collect();
        liste.sort_by_cached_key(|c| (nu(&c.site).to_owned(), c.compte.clone()));
        liste
    }

    pub fn mot(&self, id: u64) -> Resultat<Zeroizing<String>> {
        self.consulter(|fiches| {
            let f = fiches.iter().find(|f| f.id == id).ok_or(Erreur::Compte)?;
            Ok(Zeroizing::new(f.mot.clone()))
        })
    }

    // [COF-08]
    pub fn pour_la_page(&self, id: u64, page: &Url) -> Resultat<(String, Zeroizing<String>)> {
        self.consulter(|fiches| {
            fiches
                .iter()
                .find(|f| f.id == id && correspond(&f.site, page))
                .map(|f| (f.compte.clone(), Zeroizing::new(f.mot.clone())))
                .ok_or(Erreur::Compte)
        })
    }

    pub fn ajouter(&self, site: &str, compte: &str, mot: &str) -> Resultat<()> {
        let site = origine(site).ok_or(Erreur::Reglage("l'adresse du site n'est pas valable"))?;
        if mot.is_empty() {
            return Err(Erreur::Reglage("le mot de passe est vide"));
        }
        self.modifier(|fiches| {
            let connu = fiches
                .iter_mut()
                .find(|f| f.site == site && f.compte == compte.trim());
            if let Some(f) = connu {
                f.mot.zeroize();
                f.mot = mot.into();
            } else {
                poser(fiches, site, compte.trim(), mot);
            }
            Ok(())
        })
    }

    // [COF-13]
    pub fn compare(&self, site: &str, compte: &str, mot: &str) -> Option<bool> {
        let garde = self.garde();
        let fiches = &garde.as_ref()?.fiches;
        let meme = |f: &&Fiche| nu(&f.site) == nu(site);
        if compte.trim().is_empty() && fiches.iter().filter(meme).any(|f| f.mot == mot) {
            return Some(true);
        }
        let f = fiches
            .iter()
            .filter(meme)
            .find(|f| f.compte == compte.trim())?;
        Some(f.mot == mot)
    }

    // [COF-14]
    pub fn changer(&self, ancien: &str, nouveau: &str) -> Resultat<()> {
        if nouveau.chars().count() < LONGUEUR {
            return Err(Erreur::Reglage(TROP_COURT));
        }
        let f = self.lire()?;
        let ancienne = deriver(ancien, &octets(&f.sel)?, f.memoire, f.passes)?;
        let sel = hasard()?;
        let cle = deriver(nouveau, &sel, MEMOIRE, PASSES)?;
        let mut garde = self.garde();
        let ouvert = garde.as_mut().ok_or(Erreur::Ferme)?;
        if *ancienne != *ouvert.cle {
            return Err(Erreur::Coffre);
        }
        if f.nonce != ouvert.nonce {
            return Err(Erreur::Perime);
        }
        let avant = (
            std::mem::replace(&mut ouvert.cle, cle),
            ouvert.sel,
            ouvert.memoire,
            ouvert.passes,
        );
        (ouvert.sel, ouvert.memoire, ouvert.passes) = (sel, MEMOIRE, PASSES);
        let ecrit = ouvert.sceller(&ouvert.fiches).and_then(|f| {
            ecrire(&self.fichier, &serde_json::to_vec(&f)?)?;
            Ok(f.nonce)
        });
        match ecrit {
            Ok(nonce) => {
                ouvert.nonce = nonce;
                Ok(())
            }
            Err(e) => {
                (ouvert.cle, ouvert.sel, ouvert.memoire, ouvert.passes) = avant;
                Err(e)
            }
        }
    }

    pub fn retirer(&self, id: u64) -> Resultat<()> {
        self.modifier(|fiches| {
            fiches.retain(|f| f.id != id);
            Ok(())
        })
    }

    // [COF-09]
    pub fn importer(&self, texte: &str) -> Resultat<Bilan> {
        let (lignes, ignores) = lire_csv(texte)?;
        self.modifier(|fiches| {
            let mut bilan = Bilan {
                ignores,
                ..Default::default()
            };
            for l in &lignes {
                match fiches
                    .iter()
                    .find(|f| f.site == l.site && f.compte == l.compte)
                {
                    Some(f) if f.mot == l.mot => bilan.presents += 1,
                    Some(_) => bilan.differents += 1,
                    None => {
                        poser(fiches, l.site.clone(), &l.compte, &l.mot);
                        bilan.ajoutes += 1;
                    }
                }
            }
            Ok(bilan)
        })
    }
}

fn poser(fiches: &mut Vec<Fiche>, site: String, compte: &str, mot: &str) {
    fiches.push(Fiche {
        id: fiches.iter().map(|f| f.id).max().unwrap_or_default() + 1,
        site,
        compte: compte.into(),
        mot: mot.into(),
    });
}

// [COF-10]
fn lire_csv(texte: &str) -> Resultat<(Vec<Fiche>, usize)> {
    if texte.len() > TAILLE_CSV {
        return Err(Erreur::Format);
    }
    let texte = texte.trim_start_matches('\u{feff}');
    let premiere = texte.lines().next().unwrap_or_default();
    let separateur = if premiere.matches(';').count() > premiere.matches(',').count() {
        b';'
    } else {
        b','
    };
    let mut lecteur = csv::ReaderBuilder::new()
        .delimiter(separateur)
        .flexible(true)
        .from_reader(texte.as_bytes());
    let titres: Vec<String> = lecteur
        .headers()
        .map_err(|_| Erreur::Format)?
        .iter()
        .map(|t| t.trim().to_lowercase())
        .collect();
    let colonne = |noms: &[&str]| titres.iter().position(|t| noms.contains(&t.as_str()));
    let site = colonne(&["url", "login_uri", "website", "web site"]).ok_or(Erreur::Colonnes)?;
    let mot = colonne(&["password", "login_password"]).ok_or(Erreur::Colonnes)?;
    let compte = colonne(&["username", "login_username", "user name", "login"]);
    let (mut lignes, mut ignores) = (Vec::new(), 0);
    for ligne in lecteur.records() {
        let Ok(ligne) = ligne else {
            ignores += 1;
            continue;
        };
        let secret = ligne.get(mot).unwrap_or_default();
        let adresse = ligne.get(site).unwrap_or_default();
        match origine(adresse.split(',').next().unwrap_or_default()) {
            Some(site) if !secret.is_empty() => lignes.push(Fiche {
                id: 0,
                site,
                compte: compte
                    .and_then(|c| ligne.get(c))
                    .unwrap_or_default()
                    .trim()
                    .into(),
                mot: secret.into(),
            }),
            _ => ignores += 1,
        }
    }
    Ok((lignes, ignores))
}

// [COF-11]
fn origine(texte: &str) -> Option<String> {
    let texte = texte.trim();
    let url = if texte.contains("://") {
        Url::parse(texte)
    } else {
        Url::parse(&format!("https://{texte}"))
    }
    .ok()?;
    (matches!(url.scheme(), "http" | "https") && url.has_host())
        .then(|| url.origin().ascii_serialization())
}

fn nu(site: &str) -> &str {
    let hote = site.split_once("://").map_or(site, |(_, h)| h);
    hote.strip_prefix("www.").unwrap_or(hote)
}

pub fn correspond(site: &str, page: &Url) -> bool {
    let Some(ici) = origine(page.as_str()) else {
        return false;
    };
    nu(site) == nu(&ici) && (site.starts_with("http://") || ici.starts_with("https://"))
}

// [COF-12]
pub fn script(origine: &str, compte: &str, mot: &str) -> Resultat<Zeroizing<String>> {
    let [origine, compte] = [origine, compte].map(serde_json::to_string);
    let mot = Zeroizing::new(serde_json::to_string(mot)?);
    Ok(Zeroizing::new(format!(
        "(()=>{{if(location.origin!=={})return'ailleurs';const compte={},secret={};{}}})()",
        origine?,
        compte?,
        *mot,
        include_str!("remplir.js")
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOT: &str = "cheval agrafe pile";

    fn neuf(dossier: &tempfile::TempDir) -> Coffre {
        Coffre::nouveau(dossier.path().join("coffre.json"))
    }

    fn page(u: &str) -> Url {
        Url::parse(u).unwrap()
    }

    #[test]
    fn aller_retour_chiffre() {
        let d = tempfile::tempdir().unwrap();
        let c = neuf(&d);
        assert!(c.creer("trop court").is_err() && !c.existe());
        c.creer(MOT).unwrap();
        c.ajouter("https://www.a.fr/connexion", " loic ", "s3cret-é")
            .unwrap();
        let brut = std::fs::read_to_string(&c.fichier).unwrap();
        assert!(!brut.contains("s3cret") && !brut.contains("a.fr") && !brut.contains("loic"));
        c.fermer();
        assert!(matches!(c.mot(1), Err(Erreur::Ferme)));
        assert!(matches!(
            c.ouvrir("mauvais mot de passe"),
            Err(Erreur::Coffre)
        ));
        c.ouvrir(MOT).unwrap();
        assert_eq!(c.mot(1).unwrap().as_str(), "s3cret-é");
        assert_eq!(c.comptes(None)[0].site, "https://www.a.fr");
        c.ajouter("https://www.a.fr", "loic", "neuf").unwrap();
        assert_eq!(
            (c.comptes(None).len(), c.mot(1).unwrap().as_str()),
            (1, "neuf")
        );
        assert!(c.creer(MOT).is_err());
        c.retirer(1).unwrap();
        assert!(c.comptes(None).is_empty());
    }

    #[test]
    fn changement_du_mot_principal() {
        let d = tempfile::tempdir().unwrap();
        let c = neuf(&d);
        c.creer(MOT).unwrap();
        c.ajouter("a.fr", "moi", "x").unwrap();
        assert_eq!(c.compare("https://www.a.fr", "moi", "x"), Some(true));
        assert_eq!(c.compare("https://a.fr", "moi", "y"), Some(false));
        assert_eq!(c.compare("https://a.fr", "", "x"), Some(true));
        assert_eq!(c.compare("https://a.fr", "toi", "x"), None);
        let nouveau = "une autre phrase longue";
        assert!(matches!(c.changer("faux", nouveau), Err(Erreur::Coffre)));
        assert!(c.changer(MOT, "court").is_err());
        c.changer(MOT, nouveau).unwrap();
        c.ajouter("b.fr", "moi", "z").unwrap();
        c.fermer();
        assert!(matches!(c.ouvrir(MOT), Err(Erreur::Coffre)));
        c.ouvrir(nouveau).unwrap();
        assert_eq!(c.comptes(None).len(), 2);
    }

    #[test]
    fn fichier_modifie_refuse() {
        let d = tempfile::tempdir().unwrap();
        let (c, autre) = (neuf(&d), neuf(&d));
        c.creer(MOT).unwrap();
        autre.ouvrir(MOT).unwrap();
        autre.ajouter("b.fr", "x", "y").unwrap();
        assert!(matches!(c.ajouter("a.fr", "x", "y"), Err(Erreur::Perime)));
        let mut f = c.lire().unwrap();
        f.passes = 2;
        std::fs::write(&c.fichier, serde_json::to_vec(&f).unwrap()).unwrap();
        assert!(matches!(c.ouvrir(MOT), Err(Erreur::Coffre)));
        f.memoire = u32::MAX;
        std::fs::write(&c.fichier, serde_json::to_vec(&f).unwrap()).unwrap();
        assert!(matches!(c.ouvrir(MOT), Err(Erreur::Coffre)));
    }

    #[test]
    fn verrouillage_au_repos() {
        let d = tempfile::tempdir().unwrap();
        let c = neuf(&d);
        let tour = c.creer(MOT).unwrap();
        assert_eq!(c.veiller(tour), Some(false));
        assert_eq!(c.veiller(tour.wrapping_add(1)), None);
        if let Some(o) = c.garde().as_mut() {
            o.touche = Instant::now().checked_sub(REPOS).unwrap();
        }
        assert_eq!(c.veiller(tour), Some(true));
        assert!(!c.ouvert());
    }

    #[test]
    fn sites_reconnus() {
        assert!(correspond("https://a.fr", &page("https://www.a.fr/x")));
        assert!(correspond("http://a.fr", &page("https://a.fr")));
        assert!(correspond(
            "http://127.0.0.1:81",
            &page("http://127.0.0.1:81/")
        ));
        for faux in [
            "http://a.fr",
            "https://a.fr.pirate.com",
            "https://faux-a.fr",
            "https://mail.a.fr",
            "https://a.fr:8443",
            "file:///a.fr",
        ] {
            assert!(!correspond("https://a.fr", &page(faux)), "{faux}");
        }
    }

    #[test]
    fn exports_connus() {
        let d = tempfile::tempdir().unwrap();
        let c = neuf(&d);
        c.creer(MOT).unwrap();
        let chrome = "name,url,username,password,note\nA,https://a.fr/login,moi,\"p,1\"\"\",\nApp,android://x@com.y/,moi,z,\n";
        let bilan = c.importer(chrome).unwrap();
        assert_eq!((bilan.ajoutes, bilan.ignores), (1, 1));
        assert_eq!(c.mot(1).unwrap().as_str(), "p,1\"");
        let firefox = "\u{feff}\"url\",\"username\",\"password\",\"httpRealm\"\n\"https://a.fr\",\"moi\",\"p2\",\"\"\n\"https://b.fr\",\"\",\"q\",\"\"\n";
        let bilan = c.importer(firefox).unwrap();
        assert_eq!((bilan.ajoutes, bilan.differents), (1, 1));
        assert_eq!(c.mot(1).unwrap().as_str(), "p,1\"");
        let bitwarden = "folder,type,name,login_uri,login_username,login_password\n,login,C,\"https://c.fr,https://d.fr\",u,v\n";
        assert_eq!(c.importer(bitwarden).unwrap().ajoutes, 1);
        assert_eq!(c.importer(chrome).unwrap().presents, 1);
        assert_eq!(
            c.importer("Title;Username;Password;URL\nx;u;p;e.fr\n")
                .unwrap()
                .ajoutes,
            1
        );
        assert!(matches!(c.importer("a,b\n1,2\n"), Err(Erreur::Colonnes)));
    }

    #[test]
    fn script_echappe() {
        let s = script("https://a.fr", "a\"b", "');alert(1)//\\").unwrap();
        assert!(s.contains(r#"compte="a\"b""#) && s.contains(r#"secret="');alert(1)//\\""#));
    }
}
