use serde::Serialize;

// [ONG-01]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Onglet {
    pub id: u32,
    pub url: String,
    pub titre: String,
    pub charge: bool,
    pub veille: bool,
}

// [ONG-02]
#[derive(Debug, Default, Clone, Serialize)]
pub struct Onglets {
    pub liste: Vec<Onglet>,
    pub actif: Option<u32>,
    #[serde(skip)]
    dernier: u32,
    #[serde(skip)]
    fermes: Vec<String>,
}

impl Onglets {
    pub fn ajouter(&mut self, url: &str) -> u32 {
        self.dernier += 1;
        self.liste.push(Onglet {
            id: self.dernier,
            url: url.into(),
            titre: String::new(),
            charge: true,
            veille: false,
        });
        self.actif = Some(self.dernier);
        self.dernier
    }

    pub fn trouver(&mut self, id: u32) -> Option<&mut Onglet> {
        self.liste.iter_mut().find(|o| o.id == id)
    }

    // [ONG-03]
    pub fn retirer(&mut self, id: u32) -> bool {
        let Some(rang) = self.liste.iter().position(|o| o.id == id) else {
            return false;
        };
        self.fermes.push(self.liste.remove(rang).url);
        if self.fermes.len() > 25 {
            self.fermes.remove(0);
        }
        if self.actif == Some(id) {
            self.actif = self.liste.get(rang).or(self.liste.last()).map(|o| o.id);
        }
        true
    }

    // [ONG-05]
    pub fn rouvrir(&mut self) -> Option<String> {
        self.fermes.pop()
    }

    // [ONG-06]
    pub fn voisin(&self, pas: isize) -> Option<u32> {
        let n = isize::try_from(self.liste.len()).ok().filter(|n| *n > 0)?;
        let rang = self
            .actif
            .and_then(|a| self.liste.iter().position(|o| o.id == a))?;
        let suivant = (isize::try_from(rang).ok()? + pas).rem_euclid(n);
        self.liste.get(usize::try_from(suivant).ok()?).map(|o| o.id)
    }

    pub fn rang(&self, n: usize) -> Option<u32> {
        if n == 9 {
            self.liste.last()
        } else {
            self.liste.get(n.checked_sub(1)?)
        }
        .map(|o| o.id)
    }

    // [ONG-07]
    pub fn reprendre(&mut self, session: Vec<(String, String)>, rang: usize) {
        for (url, titre) in session {
            let id = self.ajouter(&url);
            if let Some(o) = self.trouver(id) {
                o.titre = titre;
                o.veille = true;
                o.charge = false;
            }
        }
        self.actif = self.liste.get(rang).or(self.liste.last()).map(|o| o.id);
    }

    // [ONG-04]
    pub fn endormir(&mut self, id: u32) -> bool {
        if self.actif == Some(id) {
            return false;
        }
        match self.trouver(id) {
            Some(o) if !o.veille => {
                o.veille = true;
                o.charge = false;
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trois() -> Onglets {
        let mut o = Onglets::default();
        for u in ["a", "b", "c"] {
            o.ajouter(u);
        }
        o
    }

    #[test]
    fn fermer_garde_un_voisin() {
        let mut o = trois();
        o.actif = Some(2);
        assert!(o.retirer(2));
        assert_eq!(o.actif, Some(3));
        assert!(o.retirer(3));
        assert_eq!(o.actif, Some(1));
        assert!(o.retirer(1));
        assert_eq!(o.actif, None);
        assert!(!o.retirer(1));
        assert_eq!(o.ajouter("d"), 4);
    }

    #[test]
    fn voisins_et_rangs() {
        let mut o = trois();
        assert_eq!(o.voisin(1), Some(1));
        o.actif = Some(1);
        assert_eq!(o.voisin(-1), Some(3));
        assert_eq!(
            (o.rang(1), o.rang(9), o.rang(4), o.rang(0)),
            (Some(1), Some(3), None, None)
        );
        assert_eq!(Onglets::default().voisin(1), None);
    }

    #[test]
    fn rouvrir_dans_l_ordre_inverse() {
        let mut o = trois();
        o.retirer(1);
        o.retirer(3);
        assert_eq!(o.rouvrir().as_deref(), Some("c"));
        assert_eq!(o.rouvrir().as_deref(), Some("a"));
        assert_eq!(o.rouvrir(), None);
    }

    #[test]
    fn reprise_en_veille() {
        let mut o = Onglets::default();
        o.reprendre(vec![("a".into(), "A".into()), ("b".into(), "B".into())], 0);
        assert!(o.liste.iter().all(|x| x.veille && !x.charge));
        assert_eq!(o.actif, Some(1));
        o.reprendre(Vec::new(), 7);
        assert_eq!(o.actif, Some(2));
    }

    #[test]
    fn veille_jamais_sur_l_actif() {
        let mut o = trois();
        assert!(!o.endormir(3));
        assert!(o.endormir(1));
        assert!(!o.endormir(1));
    }
}
