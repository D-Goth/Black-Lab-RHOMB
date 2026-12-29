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
        self.liste.remove(rang);
        if self.actif == Some(id) {
            self.actif = self.liste.get(rang).or(self.liste.last()).map(|o| o.id);
        }
        true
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
    fn veille_jamais_sur_l_actif() {
        let mut o = trois();
        assert!(!o.endormir(3));
        assert!(o.endormir(1));
        assert!(!o.endormir(1));
    }
}
