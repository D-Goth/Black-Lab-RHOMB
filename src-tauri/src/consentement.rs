use regex::Regex;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::OnceLock;

// [CON-01]
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Index {
    generic_rule_range: [usize; 2],
    frame_rule_range: [usize; 2],
    specific_rule_range: [usize; 2],
    generic_string_end: usize,
    frame_string_end: usize,
}

#[derive(Deserialize)]
struct Regles {
    v: u32,
    s: Vec<Value>,
    r: Vec<Vec<Value>>,
    index: Index,
}

fn regles() -> Option<&'static Regles> {
    static REGLES: OnceLock<Option<Regles>> = OnceLock::new();
    REGLES
        .get_or_init(|| serde_json::from_str(include_str!("../blocage/consentement.json")).ok())
        .as_ref()
}

// [CON-02]
fn choisir(url: &str, haut: bool) -> Option<Value> {
    let tout = regles()?;
    let i = &tout.index;
    let convient = |r: &&Vec<Value>| {
        let contexte = r.get(4).and_then(Value::as_u64).unwrap_or(22);
        let motif = r.get(3).and_then(Value::as_str).unwrap_or_default();
        let place = if haut {
            contexte != 1
        } else {
            ![20, 22, 10, 12].contains(&contexte)
        };
        place && (motif.is_empty() || Regex::new(motif).is_ok_and(|m| m.is_match(url)))
    };
    let tranche = |[a, b]: [usize; 2]| tout.r.get(a..b).unwrap_or_default();
    if !haut {
        let r: Vec<_> = tranche(i.frame_rule_range)
            .iter()
            .filter(convient)
            .collect();
        return (!r.is_empty())
            .then(|| json!({ "v": tout.v, "s": tout.s.get(..i.frame_string_end), "r": r }));
    }
    let propres: Vec<_> = tranche(i.specific_rule_range)
        .iter()
        .filter(convient)
        .collect();
    let fin = if propres.is_empty() {
        i.generic_string_end
    } else {
        tout.s.len()
    };
    let r: Vec<_> = tranche(i.generic_rule_range)
        .iter()
        .chain(propres)
        .collect();
    Some(json!({ "v": tout.v, "s": tout.s.get(..fin), "r": r }))
}

// [CON-03]
pub fn script(url: &str, haut: bool) -> Option<String> {
    let regles = choisir(url, haut)?;
    let muet = json!({
        "lifecycle": false, "rulesteps": false, "detectionsteps": false, "evals": false,
        "errors": false, "messages": false, "waits": false,
    });
    let config = json!({
        "enabled": true, "autoAction": "optOut", "disabledCmps": [], "enablePrehide": true,
        "enableCosmeticRules": true, "enableGeneratedRules": true, "detectRetries": 20,
        "isMainWorld": false, "prehideTimeout": 2000, "enableHeuristicDetection": true,
        "logs": muet,
    });
    Some(format!(
        "(()=>{{const compact={regles},config={config};\
         window.autoconsentSendMessage=m=>{{\
         if(m.type==='init')setTimeout(()=>window.autoconsentReceiveMessage({{type:'initResp',rules:{{autoconsent:[],compact}},config}}));\
         else if(m.type==='eval')rhombe(JSON.stringify({{genre:'evaluer',url:location.href,haut:{haut},id:m.id,code:m.code}}));\
         else if(m.type==='optOutResult'&&m.result)rhombe(JSON.stringify({{genre:'refuse',url:location.href,haut:{haut},cmp:m.cmp}}));\
         return Promise.resolve()}}}})();\n{}",
        include_str!("../blocage/autoconsent.js")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regles_choisies_par_page() {
        let nombre = |v: &Value| v["r"].as_array().unwrap().len();
        let commun = choisir("https://exemple.fr/", true).unwrap();
        let propre = choisir("https://zr.ru/", true).unwrap();
        assert!(nombre(&commun) > 500 && nombre(&propre) == nombre(&commun) + 1);
        assert!(propre["s"].as_array().unwrap().len() > commun["s"].as_array().unwrap().len());
        assert!(
            script("https://exemple.fr/", true)
                .unwrap()
                .contains("optOut")
        );
    }

    #[test]
    #[ignore = "écrit un fichier pour l'essai dans un navigateur"]
    fn ecrire_script() {
        std::fs::write(
            std::env::var("SORTIE").unwrap(),
            script("https://exemple.fr/", true).unwrap(),
        )
        .unwrap();
    }
}
