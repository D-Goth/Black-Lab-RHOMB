"use strict";
// [UII-13]
Object.freeze(Object.prototype);
const $ = (id) => document.getElementById(id);
const pont = window.__TAURI_INTERNALS__;
const invoke = (nom, options) => pont.invoke(nom, options);
const listen = (event, suite) =>
  invoke("plugin:event|listen", { event, target: { kind: "Any" }, handler: pont.transformCallback(suite) });
const racine = document.documentElement;
let etat = { liste: [], actif: null, interne: "accueil" };
let regles = null;

// [UII-01]
let minuteur;
const dire = (texte) => {
  $("message").textContent = texte;
  $("message").hidden = false;
  clearTimeout(minuteur);
  minuteur = setTimeout(() => ($("message").hidden = true), 4000);
};
const demander = (nom, options) => invoke(nom, options).catch((e) => dire(String(e)));

const icone = (nom) => {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  const use = document.createElementNS("http://www.w3.org/2000/svg", "use");
  svg.setAttribute("class", "i");
  svg.setAttribute("aria-hidden", "true");
  use.setAttribute("href", `#i-${nom}`);
  svg.append(use);
  return svg;
};
const bouton = (classe, nom, action) => {
  const b = document.createElement("button");
  b.type = "button";
  b.className = classe;
  if (nom) b.title = nom;
  if (nom) b.setAttribute("aria-label", nom);
  b.onclick = action;
  return b;
};
const hote = (url) => {
  try {
    return new URL(url).hostname.replace(/^www\./, "");
  } catch {
    return url;
  }
};

// [UII-02]
const ligne = (o) => {
  const actif = !etat.interne && o.id === etat.actif;
  const div = document.createElement("div");
  div.className = `onglet${actif ? " actif" : ""}${o.charge ? " charge" : ""}${o.veille ? " veille" : ""}`;
  const nom = o.titre || hote(o.url);
  const va = bouton("va", "", () => demander("activer", { id: o.id }));
  va.title = nom;
  va.dataset.id = o.id;
  if (actif) va.setAttribute("aria-current", "true");
  const texte = document.createElement("span");
  texte.textContent = nom;
  va.append(document.createElement("i"), texte);
  const dodo = bouton("petit dodo", o.veille ? "En veille" : "Mettre en veille", () => demander("endormir", { id: o.id }));
  dodo.disabled = o.veille;
  dodo.append(icone("lune"));
  const clore = bouton("petit clore", `Fermer ${nom}`, () => demander("fermer", { id: o.id }));
  clore.append(icone("croix"));
  div.append(va, dodo, clore);
  div.onauxclick = (e) => e.button === 1 && demander("fermer", { id: o.id });
  return div;
};

// [UII-03]
const afficher = (nouveau) => {
  const avant = etat;
  etat = nouveau;
  const dedans = document.activeElement?.dataset?.id;
  $("onglets").replaceChildren(...etat.liste.map(ligne));
  if (dedans) document.querySelector(`[data-id="${CSS.escape(dedans)}"]`)?.focus();
  const page = etat.interne ? null : etat.liste.find((o) => o.id === etat.actif);
  $("accueil").hidden = etat.interne !== "accueil";
  $("reglages").hidden = etat.interne !== "reglages";
  $("vers-reglages").classList.toggle("actif", etat.interne === "reglages");
  if (avant.actif !== etat.actif || avant.interne !== etat.interne) {
    cacherTrousseau();
    cacherEtude();
    montrerOffre();
  }
  marquerBouclier();
  if (avant.interne === "reglages" && etat.interne !== "reglages") {
    fermerSaisies();
    dessinerComptes();
  }
  if (etat.interne === "reglages" && avant.interne !== "reglages") ouvrirCategorie(categorie);
  for (const id of ["arriere", "avant", "recharger", "detacher", "marquer", "remplir", "bouclier"]) $(id).disabled = !page;
  if (document.activeElement !== $("adresse") || avant.actif !== etat.actif || avant.interne !== etat.interne) {
    $("adresse").value = page && page.url !== "about:blank" ? page.url : "";
  }
  etoiler();
  if (etat.interne === "accueil" && avant.interne !== "accueil") $("question").focus();
};

// [UII-04]
const envoyer = (champ, commande) => (e) => {
  e.preventDefault();
  const texte = $(champ).value;
  if (!texte.trim()) return;
  $(champ).blur();
  demander(commande(), { texte });
  if (champ === "question") $(champ).value = "";
};
$("barre").onsubmit = envoyer("adresse", () => (etat.interne ? "ouvrir" : "naviguer"));
$("chercher").onsubmit = envoyer("question", () => "ouvrir");
$("adresse").onfocus = () => setTimeout(() => $("adresse").select());
$("nouveau").onclick = () => demander("interne", { page: "accueil" });
$("colonne").onclick = () => changer({ colonne_visible: !regles.colonne_visible });
$("marquer").onclick = () => demander("favori").then(chargerFavoris);
$("vers-reglages").onclick = () => demander("interne", { page: "reglages" });
$("arriere").onclick = () => demander("historique", { avant: false });
$("avant").onclick = () => demander("historique", { avant: true });
$("recharger").onclick = () => demander("recharger");
$("detacher").onclick = () => demander("video");
$("reduire").onclick = () => demander("fenetre", { action: "reduire" });
$("agrandir").onclick = () => demander("fenetre", { action: "agrandir" });
$("quitter").onclick = () => demander("fenetre", { action: "fermer" });

// [UII-05]
addEventListener("keydown", (e) => {
  if (!e.ctrlKey || e.altKey) return;
  const touche = e.key.toLowerCase();
  if (touche === "t") $("nouveau").click();
  else if (touche === "l") $("adresse").focus();
  else if (touche === "w" && !etat.interne && etat.actif) demander("fermer", { id: etat.actif });
  else if (["r", "p", "f", "u", "j"].includes(touche)) void 0;
  else return;
  e.preventDefault();
});
addEventListener("contextmenu", (e) => e.target.matches("input") || e.preventDefault());

// [UII-15]
const compte = (n, un, plusieurs) => `${n.toLocaleString("fr-FR")} ${n > 1 ? plusieurs : un}`;
let favoris = [];
const ouverts = new Set();
let attente = null;
const etoiler = () => {
  const page = etat.interne ? null : etat.liste.find((o) => o.id === etat.actif);
  const connu = Boolean(page && favoris.some((f) => f.url === page.url));
  $("marquer").classList.toggle("actif", connu);
  $("marquer").setAttribute("aria-pressed", connu);
};
const chargerFavoris = async () => {
  favoris = (await demander("favoris")) || [];
  dessinerFavoris();
  etoiler();
};
const ranger = (e, parent) => {
  e.preventDefault();
  e.stopPropagation();
  const id = Number(e.dataTransfer.getData("text/rhomb"));
  if (id && id !== parent) demander("ranger", { id, parent }).then(chargerFavoris);
};
const cible = (zone, parent) => {
  zone.ondragover = (e) => {
    if (!e.dataTransfer.types.includes("text/rhomb")) return;
    e.preventDefault();
    e.stopPropagation();
    if (parent !== null) zone.classList.add("cible");
  };
  zone.ondragleave = () => zone.classList.remove("cible");
  zone.ondrop = (e) => ranger(e, parent);
};
const ligneFavori = (f, niveau) => {
  const div = document.createElement("div");
  const dossier = f.url === null;
  div.className = "fav";
  div.style.setProperty("--n", Math.min(niveau, 6));
  div.draggable = true;
  div.ondragstart = (e) => {
    e.stopPropagation();
    e.dataTransfer.setData("text/rhomb", f.id);
  };
  const nom = f.titre || hote(f.url);
  const va = bouton("va", "", () => {
    if (!dossier) return demander("ouvrir", { texte: f.url });
    if (!ouverts.delete(f.id)) ouverts.add(f.id);
    dessinerFavoris();
  });
  va.title = dossier ? nom : `${nom}\n${f.url}`;
  if (dossier) va.setAttribute("aria-expanded", ouverts.has(f.id));
  const marque = dossier ? icone("range") : document.createElement("b");
  if (!dossier) marque.textContent = hote(f.url)[0].toUpperCase();
  const texte = document.createElement("span");
  texte.textContent = nom;
  va.append(marque, texte);
  const otage = bouton("petit", `Supprimer ${nom}`, () => {
    if (dossier && !otage.classList.contains("confirmer") && favoris.some((x) => x.parent === f.id)) {
      otage.classList.add("confirmer");
      return dire("Ce dossier n'est pas vide. Cliquez encore pour le supprimer avec son contenu.");
    }
    demander("retirer", { id: f.id }).then(chargerFavoris);
  });
  otage.append(icone("croix"));
  div.append(va);
  if (dossier && favoris.some((x) => x.parent === f.id && x.url !== null)) {
    const tout = bouton("petit", `Ouvrir les liens de ${nom} en onglets`, () => {
      if (!etat.liste.length) return deployer(f.id, false);
      attente = attente === f.id ? null : f.id;
      dessinerFavoris();
    });
    tout.append(icone("deployer"));
    div.append(tout);
  }
  div.append(otage);
  if (dossier) cible(div, f.id);
  return div;
};
const deployer = (id, remplacer) => {
  attente = null;
  dessinerFavoris();
  return demander("deployer", { id, remplacer });
};
const question = (f) => {
  const div = document.createElement("div");
  div.className = "poser";
  const texte = document.createElement("p");
  const n = favoris.filter((x) => x.parent === f.id && x.url !== null).length;
  texte.textContent = `${compte(Math.min(n, 100), "lien", "liens")} à ouvrir. Que faire des onglets actuels ?`;
  const zone = document.createElement("div");
  zone.className = "choix";
  for (const [nom, titre, remplacer] of [
    ["Remplacer", "Ferme les onglets actuels et libère leur mémoire", true],
    ["Ajouter", "Garde les onglets actuels", false],
  ]) {
    const b = bouton("", titre, () => deployer(f.id, remplacer));
    b.textContent = nom;
    zone.append(b);
  }
  div.append(texte, zone);
  return div;
};
const dessinerFavoris = () => {
  const enfants = Map.groupBy(favoris, (f) => f.parent);
  const lignes = [];
  const ajouter = (parent, niveau) => {
    for (const f of enfants.get(parent) || []) {
      lignes.push(ligneFavori(f, niveau));
      if (attente === f.id) lignes.push(question(f));
      if (f.url === null && ouverts.has(f.id)) ajouter(f.id, niveau + 1);
    }
  };
  ajouter(null, 0);
  if (!lignes.length) {
    const vide = document.createElement("p");
    vide.className = "vide";
    vide.textContent = "L'étoile ajoute la page affichée.";
    lignes.push(vide);
  }
  $("favoris").replaceChildren(...lignes);
};
cible($("favoris"), null);
$("nouveau-dossier").onclick = () => {
  $("nommer").hidden = !$("nommer").hidden;
  $("nom-dossier").value = "";
  if (!$("nommer").hidden) $("nom-dossier").focus();
};
$("nommer").onsubmit = (e) => {
  e.preventDefault();
  const titre = $("nom-dossier").value;
  $("nommer").hidden = true;
  if (titre.trim()) demander("dossier", { titre }).then(chargerFavoris);
};
$("nom-dossier").onkeydown = (e) => e.key === "Escape" && ($("nommer").hidden = true);

// [UII-16]
const LARGEUR = 264;
const largeur = (x) => Math.round(Math.min(480, Math.max(180, x)));
$("poignee").onpointerdown = (e) => {
  $("poignee").setPointerCapture(e.pointerId);
  document.body.classList.add("tire");
  let cachee = false;
  $("poignee").onpointermove = (m) => {
    cachee = m.clientX < 110;
    racine.style.setProperty("--colonne", `${largeur(m.clientX)}px`);
  };
  $("poignee").onlostpointercapture = (m) => {
    $("poignee").onpointermove = null;
    document.body.classList.remove("tire");
    changer(cachee ? { colonne_visible: false } : { colonne: largeur(m.clientX) });
  };
};
$("poignee").ondblclick = () => changer({ colonne: LARGEUR });
$("poignee").onkeydown = (e) => {
  const pas = { ArrowLeft: -16, ArrowRight: 16 }[e.key];
  if (pas) changer({ colonne: largeur(regles.colonne + pas) });
};

// [UII-17]
let categorie = "apparence";
const ouvrirCategorie = (nom) => {
  categorie = nom;
  for (const b of document.querySelectorAll("[data-categorie]")) {
    const choisie = b.dataset.categorie === nom;
    b.classList.toggle("actif", choisie);
    b.setAttribute("aria-current", choisie);
  }
  for (const p of document.querySelectorAll("[data-panneau]")) p.hidden = p.dataset.panneau !== nom;
  if (nom === "historique") chargerVisites();
  if (nom === "import") chargerSources();
  if (nom === "saisie") chargerCoffre();
  else fermerSaisies();
};
for (const b of document.querySelectorAll("[data-categorie]")) b.onclick = () => ouvrirCategorie(b.dataset.categorie);

// [UII-18]
let debut = 0;
let demande = 0;
const quand = (s) => {
  const d = new Date(s * 1000);
  const jour = d.toDateString() === new Date().toDateString();
  return d.toLocaleString("fr-FR", jour ? { hour: "2-digit", minute: "2-digit" } : { day: "numeric", month: "short", year: "numeric" });
};
const chargerVisites = async (suite = false) => {
  debut = suite ? debut + 100 : 0;
  const tour = ++demande;
  const liste = (await demander("visites", { texte: $("cherche-visites").value, debut })) || [];
  if (tour !== demande) return;
  const lignes = liste.map((v) => {
    const div = document.createElement("div");
    div.className = "visite";
    const date = document.createElement("time");
    date.textContent = quand(v.derniere);
    const va = bouton("va", "", () => demander("ouvrir", { texte: v.url }));
    const titre = document.createElement("span");
    const adresse = document.createElement("small");
    titre.textContent = v.titre || hote(v.url);
    adresse.textContent = v.url;
    va.append(titre, adresse);
    const clore = bouton("petit", "Retirer de l'historique", () => demander("oublier", { url: v.url }).then(() => div.remove()));
    clore.append(icone("croix"));
    div.append(date, va, clore);
    return div;
  });
  if (!suite) $("visites").replaceChildren();
  if (!suite && !lignes.length) {
    const vide = document.createElement("p");
    vide.className = "note";
    vide.textContent = $("cherche-visites").value ? "Aucune page ne correspond." : "Aucune page pour l'instant.";
    lignes.push(vide);
  }
  $("visites").append(...lignes);
  $("suite-visites").hidden = liste.length < 100;
};
$("cherche-visites").oninput = () => chargerVisites();
$("suite-visites").onclick = () => chargerVisites(true);

// [UII-19]
for (const b of document.querySelectorAll("[data-effacer]")) {
  const texte = b.textContent;
  const annuler = () => {
    b.classList.remove("confirmer");
    b.textContent = texte;
  };
  b.onblur = annuler;
  b.onclick = async () => {
    if (!b.classList.contains("confirmer")) {
      b.classList.add("confirmer");
      b.textContent = "Confirmer";
      return;
    }
    annuler();
    try {
      await invoke("effacer", { quoi: b.dataset.effacer });
      dire("C'est effacé.");
      if (b.dataset.effacer === "historique") chargerVisites();
      if (b.dataset.effacer === "coffre") chargerCoffre();
    } catch (e) {
      dire(String(e));
    }
  };
}

// [UII-22]
let coffre = { existe: false, ouvert: false, comptes: [] };
const fermerSaisies = () => {
  for (const id of ["mot-1", "mot-2", "mot-coffre", "mot-neuf", "mot-ancien", "mot-nouveau", "mot-nouveau-2"]) $(id).value = "";
  for (const e of document.querySelectorAll(".etat-coffre")) e.textContent = "";
};
const chargerCoffre = async () => {
  coffre = (await demander("coffre")) || coffre;
  $("creer-coffre").hidden = coffre.existe;
  $("ouvrir-coffre").hidden = !coffre.existe || coffre.ouvert;
  $("dedans").hidden = !coffre.ouvert;
  $("perdre").hidden = !coffre.existe;
  $("remplir").hidden = !coffre.existe;
  if (!coffre.ouvert) $("trousseau").hidden = true;
  dessinerComptes();
};
const ligneCompte = (c) => {
  const div = document.createElement("div");
  div.className = "compte";
  const zone = document.createElement("span");
  const site = document.createElement("span");
  const detail = document.createElement("small");
  site.textContent = hote(c.site);
  site.title = c.site;
  detail.textContent = c.compte || "Sans identifiant";
  zone.append(site, detail);
  let clair = null;
  const voir = bouton("petit", "Afficher le mot de passe", async () => {
    if (clair) {
      clair.remove();
      clair = null;
      return;
    }
    const mot = await demander("coffre_reveler", { id: c.id });
    if (typeof mot !== "string") return;
    clair = document.createElement("code");
    clair.textContent = mot;
    zone.append(clair);
  });
  voir.append(icone("oeil"));
  const copier = bouton("petit", "Copier le mot de passe", async () => {
    try {
      await invoke("coffre_copier", { id: c.id });
      dire("Copié. Le presse-papiers se vide dans 30 secondes.");
    } catch (e) {
      dire(String(e));
    }
  });
  copier.append(icone("copier"));
  const oter = bouton("petit", "Supprimer ce compte", () => {
    if (!oter.classList.contains("confirmer")) {
      oter.classList.add("confirmer");
      return dire("Cliquez encore pour supprimer ce compte.");
    }
    demander("coffre_retirer", { id: c.id }).then(chargerCoffre);
  });
  oter.onblur = () => oter.classList.remove("confirmer");
  oter.append(icone("croix"));
  div.append(zone, voir, copier, oter);
  return div;
};
const dessinerComptes = () => {
  const texte = $("cherche-comptes").value.trim().toLowerCase();
  const liste = coffre.comptes.filter((c) => `${c.site} ${c.compte}`.toLowerCase().includes(texte));
  $("comptes").replaceChildren(...liste.slice(0, 200).map(ligneCompte));
  if (liste.length && liste.length <= 200) return;
  const note = document.createElement("p");
  note.className = "note";
  note.textContent = liste.length ? `${liste.length - 200} autres comptes : précisez la recherche.` : "Aucun compte.";
  $("comptes").append(note);
};
const formulaire = (id, champs, action) => {
  $(id).onsubmit = async (e) => {
    e.preventDefault();
    const sortie = $(id).querySelector(".etat-coffre");
    const valeurs = champs.map((c) => $(c).value);
    sortie.textContent = "Un instant…";
    try {
      await action(...valeurs);
      for (const c of champs) $(c).value = "";
      sortie.textContent = "";
      chargerCoffre();
    } catch (erreur) {
      sortie.textContent = erreur instanceof Error ? erreur.message : String(erreur);
    }
  };
};
formulaire("creer-coffre", ["mot-1", "mot-2"], (mot, encore) => {
  if (mot !== encore) throw new Error("Les deux saisies sont différentes.");
  return invoke("coffre_creer", { mot });
});
formulaire("ouvrir-coffre", ["mot-coffre"], (mot) => invoke("coffre_ouvrir", { mot }));
formulaire("ajouter-compte", ["site-neuf", "compte-neuf", "mot-neuf"], (site, compte, mot) =>
  invoke("coffre_ajouter", { site, compte, mot }),
);
formulaire("changer-principal", ["mot-ancien", "mot-nouveau", "mot-nouveau-2"], async (ancien, nouveau, encore) => {
  if (nouveau !== encore) throw new Error("Les deux saisies sont différentes.");
  await invoke("coffre_changer", { ancien, nouveau });
  dire("Le mot de passe principal est changé.");
});
$("cherche-comptes").oninput = dessinerComptes;
$("verrouiller").onclick = () => demander("coffre_fermer").then(chargerCoffre);

// [UII-25]
let offre = null;
const boutons = (...liste) => {
  const zone = document.createElement("div");
  zone.className = "choix";
  for (const [texte, action, classe] of liste) {
    const b = bouton(classe || "", "", action);
    b.textContent = texte;
    zone.append(b);
  }
  return zone;
};
const phrase = (...bouts) => {
  const p = document.createElement("p");
  for (const [i, bout] of bouts.entries()) {
    const e = i % 2 ? document.createElement("strong") : document.createTextNode(bout);
    if (i % 2) e.textContent = bout;
    p.append(e);
  }
  return p;
};
const saisie = (type, texte, valeur = "") => {
  const champ = document.createElement("input");
  champ.className = "champ";
  champ.type = type;
  champ.placeholder = texte;
  champ.setAttribute("aria-label", texte);
  champ.autocomplete = "off";
  champ.value = valeur;
  return champ;
};
const montrerOffre = async () => {
  offre = await demander("proposition");
  const boite = $("proposition");
  boite.hidden = !offre || etat.interne !== null || offre.onglet !== etat.actif;
  if (boite.hidden) return boite.replaceChildren();
  const oublier = () => demander("proposition_oublier").then(montrerOffre);
  const titre = phrase(offre.connu ? "Mettre à jour le mot de passe de " : "Enregistrer cette connexion à ", hote(offre.site), offre.connu ? " dans le coffre ?" : " dans le coffre ?");
  const compte = saisie("text", "Identifiant", offre.compte);
  const principal = saisie("password", "Mot de passe principal");
  const garder = async () => {
    try {
      if (!offre.ouvert) {
        titre.textContent = "Un instant…";
        await invoke("coffre_ouvrir", { mot: principal.value });
        await chargerCoffre();
        offre = await invoke("proposition");
        if (!offre) {
          dire("Ce compte est déjà dans le coffre.");
          return montrerOffre();
        }
      }
      await invoke("proposition_garder", { compte: compte.value });
      dire("C'est enregistré dans le coffre.");
      chargerCoffre();
      montrerOffre();
    } catch (e) {
      titre.textContent = String(e);
      principal.value = "";
    }
  };
  const jamais = () => {
    changer({ jamais: [...new Set([...regles.jamais, offre.site])] });
    oublier();
  };
  boite.replaceChildren(titre, compte);
  if (!offre.ouvert) boite.append(principal);
  boite.append(boutons([offre.connu ? "Mettre à jour" : "Enregistrer", garder, "fort"], ["Pas maintenant", oublier]), boutons(["Jamais pour ce site", jamais]));
  if (!regles.colonne_visible) changer({ colonne_visible: true });
};

// [UII-26]
const nu = (h) => h.replace(/^www\./, "");
const exempte = (h) => regles.exemptes.some((e) => nu(e) === nu(h));
const marquerBouclier = () => {
  if (!regles) return;
  const page = etat.interne ? null : etat.liste.find((o) => o.id === etat.actif);
  $("bouclier").classList.toggle("coupe", !page || exempte(hote(page.url)) || !(regles.pubs || regles.cookies));
};
const cacherEtude = () => {
  $("etude").hidden = true;
  $("etude").replaceChildren();
  $("bouclier").classList.remove("actif");
};
const montrerEtude = async () => {
  const b = await demander("bilan");
  if (!b) return;
  const libre = exempte(b.hote);
  const lignes = [];
  if (libre) lignes.push(phrase("La protection est coupée sur ", nu(b.hote), "."));
  else {
    if (!regles.pubs) lignes.push(phrase("Le blocage des publicités est coupé dans les réglages."));
    else if (!b.pret) lignes.push(phrase("Les listes de blocage se téléchargent."));
    else lignes.push(phrase("", compte(b.bloques, "élément bloqué", "éléments bloqués"), " sur cette page."));
    if (b.cookies) lignes.push(phrase("Les cookies ont été refusés pour vous."));
  }
  const basculer = async () => {
    const autres = regles.exemptes.filter((e) => nu(e) !== nu(b.hote));
    regles = { ...regles, exemptes: libre ? autres : [...autres, nu(b.hote)] };
    peindre();
    await demander("regler", { reglages: regles });
    cacherEtude();
    marquerBouclier();
    demander("recharger");
  };
  $("etude").replaceChildren(...lignes, boutons([libre ? "Protéger ce site" : "Couper sur ce site", basculer]));
  $("etude").hidden = false;
  $("bouclier").classList.add("actif");
};
$("bouclier").onclick = () => {
  if (!$("etude").hidden) return cacherEtude();
  if (!regles.colonne_visible) changer({ colonne_visible: true });
  montrerEtude();
};
$("vider-exemptes").onclick = () => changer({ exemptes: [] });
$("vider-jamais").onclick = () => changer({ jamais: [] });

// [UII-23]
$("accepter").onchange = () => ($("choisir-csv").disabled = !$("accepter").checked);
$("choisir-csv").onclick = () => $("fichier-csv").click();
$("fichier-csv").onchange = async () => {
  const fichier = $("fichier-csv").files[0];
  if (!fichier || !$("accepter").checked) return;
  $("bilan-csv").textContent = "Import en cours";
  try {
    if (fichier.size > 20 * 1024 * 1024) throw new Error("Ce fichier est trop gros.");
    const b = await invoke("coffre_importer", { texte: await fichier.text() });
    const suite = [
      [b.presents, "déjà présent", "déjà présents"],
      [b.differents, "gardé tel quel : le coffre a un autre mot de passe", "gardés tels quels : le coffre a un autre mot de passe"],
      [b.ignores, "ligne ignorée", "lignes ignorées"],
    ].filter(([n]) => n);
    const bilan = [compte(b.ajoutes, "compte ajouté", "comptes ajoutés"), ...suite.map((l) => compte(...l))].join(", ");
    $("bilan-csv").textContent = `${bilan}. Supprimez maintenant « ${fichier.name} ».`;
    chargerCoffre();
  } catch (e) {
    $("bilan-csv").textContent = e instanceof Error ? e.message : String(e);
  }
  $("fichier-csv").value = "";
  $("accepter").checked = false;
  $("choisir-csv").disabled = true;
};

// [UII-24]
const cacherTrousseau = () => {
  $("trousseau").hidden = true;
  $("trousseau").replaceChildren();
  $("remplir").classList.remove("actif");
};
const montrerTrousseau = async () => {
  const vue = await demander("coffre_ici");
  if (!vue) return;
  const boite = $("trousseau");
  const titre = document.createElement("p");
  boite.replaceChildren(titre);
  if (!vue.ouvert) {
    titre.textContent = "Le coffre est verrouillé.";
    const form = document.createElement("form");
    const mot = document.createElement("input");
    mot.type = "password";
    mot.className = "champ";
    mot.placeholder = "Mot de passe principal";
    mot.autocomplete = "off";
    const zone = document.createElement("div");
    zone.className = "choix";
    const b = bouton("", "", null);
    b.type = "submit";
    b.textContent = "Déverrouiller";
    zone.append(b);
    form.append(mot, zone);
    form.onsubmit = async (e) => {
      e.preventDefault();
      titre.textContent = "Un instant…";
      try {
        await invoke("coffre_ouvrir", { mot: mot.value });
        await chargerCoffre();
        montrerTrousseau();
      } catch (erreur) {
        titre.textContent = String(erreur);
      }
      mot.value = "";
    };
    boite.append(form);
    boite.hidden = false;
    mot.focus();
  } else {
    const n = vue.comptes.length;
    titre.textContent = n ? `Remplir sur ${vue.site} avec :` : `Aucun compte dans le coffre pour ${vue.site}.`;
    const zone = document.createElement("div");
    zone.className = "choix";
    for (const c of vue.comptes) {
      const b = bouton("", "", async () => {
        const fait = await demander("coffre_remplir", { id: c.id });
        if (!fait) return;
        cacherTrousseau();
        if (fait === "compte") dire("Identifiant rempli. Passez à l'étape suivante, puis recommencez.");
        if (fait === "aucun" || fait === "ailleurs") dire("Aucun champ de connexion trouvé sur cette page.");
      });
      b.textContent = c.compte || "Sans identifiant";
      zone.append(b);
    }
    boite.append(zone);
    boite.hidden = false;
  }
  $("remplir").classList.add("actif");
};
$("remplir").onclick = () => {
  if (!$("trousseau").hidden) return cacherTrousseau();
  if (!regles.colonne_visible) changer({ colonne_visible: true });
  montrerTrousseau();
};

// [UII-20]
const chargerSources = async () => {
  const liste = (await demander("sources")) || [];
  $("sources").replaceChildren(
    ...liste.map((s) => {
      const div = document.createElement("div");
      div.className = "ligne";
      const nom = document.createElement("span");
      const detail = document.createElement("small");
      nom.append(s.nom, detail);
      const profil = `Profil ${s.profil}`;
      detail.textContent = profil;
      const zone = document.createElement("span");
      zone.className = "choix";
      const b = bouton("", "", async () => {
        const options = { cle: s.cle, favoris: $("prendre-favoris").checked, visites: $("prendre-visites").checked };
        b.disabled = true;
        b.textContent = "Import en cours";
        try {
          const bilan = await invoke("importer", options);
          detail.textContent = `${profil} · ${compte(bilan.favoris, "favori ajouté", "favoris ajoutés")}, ${compte(bilan.visites, "page d'historique lue", "pages d'historique lues")}`;
          chargerFavoris();
        } catch (e) {
          detail.textContent = `${profil} · ${e}`;
        }
        b.disabled = false;
        b.textContent = "Importer";
      });
      b.textContent = "Importer";
      zone.append(b);
      div.append(nom, zone);
      return div;
    }),
  );
  if (!liste.length) {
    const vide = document.createElement("p");
    vide.className = "note";
    vide.textContent = "Aucun autre navigateur trouvé sur cet ordinateur.";
    $("sources").append(vide);
  }
};

// [UII-21]
$("former-proxy").onsubmit = async (e) => {
  e.preventDefault();
  const nouveau = { ...regles, proxy: $("proxy").value.trim() };
  try {
    const attend = await invoke("regler", { reglages: nouveau });
    regles = nouveau;
    peindre();
    $("etat-proxy").textContent = attend ? "Enregistré. Redémarrez pour l'appliquer." : "Enregistré.";
  } catch (erreur) {
    $("etat-proxy").textContent = String(erreur);
  }
};
$("redemarrer").onclick = () => demander("redemarrer");

// [UII-06]
const RACCOURCIS = [
  ["black-lab", "https://black-lab.fr"],
  ["GitHub", "https://github.com"],
  ["YouTube", "https://www.youtube.com"],
  ["Twitch", "https://www.twitch.tv"],
  ["Discord", "https://discord.com/app"],
  ["Toolbox", "https://tools.black-lab.fr"],
  ["Suno", "https://suno.com"],
];
$("losanges").append(
  ...RACCOURCIS.map(([nom, texte], i) => {
    const b = bouton("", "", () => demander("ouvrir", { texte }));
    const span = document.createElement("span");
    const lettre = document.createElement("b");
    lettre.textContent = nom[0].toUpperCase();
    span.append(lettre, nom);
    b.append(span);
    b.style.left = `${i < 4 ? 26 + i * 156 : 104 + (i - 4) * 156}px`;
    b.style.top = `${i < 4 ? 24 : 104}px`;
    return b;
  }),
);

// [UII-07]
const clarte = (c) => {
  const [r, g, b] = [1, 3, 5].map((i) => {
    const v = parseInt(c.slice(i, i + 2), 16) / 255;
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const THEMES = {
  Fumé: { teinte: "#0e0e10", durete: 58, flou: 24, nacre: false },
  Cristal: { teinte: "#0e0e10", durete: 35, flou: 12, nacre: false },
  Givré: { teinte: "#eef1f5", durete: 72, flou: 26, nacre: false },
  Nacre: { teinte: "#2b2a33", durete: 56, flou: 26, nacre: true },
};
const ACCENTS = { "Rouge Black-Lab": "#ff1654", Orange: "#ff8a1f", Jaune: "#f5c542", Vert: "#2fd08a", Bleu: "#3fa9ff", Violet: "#a06bff" };
const TEINTES = { Fumé: "#0e0e10", Anthracite: "#3a3a40", Bordeaux: "#3d0c1a", "Bleu nuit": "#12233f", "Vert bouteille": "#12332c", Givré: "#eef1f5" };
const UNITES = { durete: " %", flou: " px", arrondi: " px" };

// [UII-08]
const peindre = () => {
  const pale = clarte(regles.teinte) > 0.4;
  const poser = (nom, valeur) => racine.style.setProperty(nom, valeur);
  poser("--accent", regles.accent);
  poser("--sur", clarte(regles.accent) > 0.35 ? "#141416" : "#fff");
  poser("--teinte", regles.teinte);
  poser("--durete", `${pale ? Math.max(regles.durete, 60) : regles.durete}%`);
  poser("--flou", `${regles.flou}px`);
  poser("--r", `${Math.round(regles.arrondi * 0.6)}px`);
  poser("--colonne", `${regles.colonne}px`);
  document.body.classList.toggle("sans-colonne", !regles.colonne_visible);
  $("colonne").setAttribute("aria-pressed", regles.colonne_visible);
  $("poignee").setAttribute("aria-valuenow", regles.colonne);
  $("proxy").value = regles.proxy;
  for (const [id, liste] of [["exemptes", regles.exemptes], ["jamais", regles.jamais.map(hote)]]) {
    $(`liste-${id}`).textContent = liste.length ? liste.join(", ") : "Aucun.";
    $(`vider-${id}`).disabled = !liste.length;
  }
  poser("--rg", `${Math.round(regles.arrondi * 0.85)}px`);
  racine.classList.toggle("pale", pale);
  racine.classList.toggle("net", !regles.verre || matchMedia("(prefers-reduced-transparency:reduce)").matches);
  $("nacre").hidden = !regles.nacre;
  const choix = (boite, liste, actif, poser) =>
    boite.replaceChildren(
      ...liste.map((nom) => {
        const b = bouton(actif(nom) ? "actif" : "", nom, () => changer(poser(nom)));
        b.setAttribute("aria-pressed", actif(nom));
        return b;
      }),
    );
  choix($("themes"), Object.keys(THEMES), (n) => Object.entries(THEMES[n]).every(([k, v]) => regles[k] === v), (n) => ({ ...THEMES[n], verre: true }));
  for (const b of $("themes").children) b.textContent = b.title;
  for (const [id, cle, liste] of [["accent", "accent", ACCENTS], ["teintes", "teinte", TEINTES]]) {
    choix($(id), Object.keys(liste), (n) => regles[cle] === liste[n], (n) => ({ [cle]: liste[n] }));
    for (const b of $(id).children) {
      const i = document.createElement("i");
      i.style.setProperty("--c", liste[b.title]);
      b.append(i);
    }
  }
  for (const champ of document.querySelectorAll("[data-regle]")) {
    const cle = champ.dataset.regle;
    if (champ.type === "checkbox") champ.checked = regles[cle];
    else champ.value = regles[cle];
    if (champ.type === "range") {
      champ.style.setProperty("--p", `${((champ.value - champ.min) / (champ.max - champ.min)) * 100}%`);
      champ.nextElementSibling.textContent = regles[cle] + UNITES[cle];
    }
  }
};

// [UII-09]
let differe;
const changer = (nouveau) => {
  regles = { ...regles, ...nouveau };
  peindre();
  clearTimeout(differe);
  differe = setTimeout(async () => {
    if (await demander("regler", { reglages: regles })) dire("Ce réglage s'appliquera au prochain démarrage.");
  }, 250);
};
for (const champ of document.querySelectorAll("[data-regle]")) {
  champ.oninput = () =>
    changer({ [champ.dataset.regle]: champ.type === "checkbox" ? champ.checked : champ.type === "range" ? Number(champ.value) : champ.value });
}

// [UII-10]
const placer = (p) => {
  if (!p) return;
  const s = $("papier").style;
  s.left = `${-p.x}px`;
  s.top = `${-p.y}px`;
  s.width = `${p.largeur}px`;
  s.height = `${p.hauteur}px`;
};
const chargerPapier = async () => {
  try {
    const octets = await invoke("fond");
    $("papier").src = URL.createObjectURL(new Blob([octets], { type: "image/jpeg" }));
    $("papier").hidden = false;
  } catch {
    $("papier").hidden = true;
  }
};

// [UII-11]
let mesure = false;
let encore = false;
const mesurer = async () => {
  if (mesure) return void (encore = true);
  mesure = true;
  const r = $("page").getBoundingClientRect();
  await invoke("zone", { zone: { x: r.x, y: r.y, largeur: r.width, hauteur: r.height } }).catch(() => {});
  mesure = false;
  if (encore) {
    encore = false;
    mesurer();
  }
};

// [UII-14]
const chercherMaj = async (demande) => {
  try {
    const { actuelle, nouvelle } = await invoke("chercher");
    $("version").textContent = `Version ${actuelle}`;
    $("installer").hidden = !nouvelle;
    $("installer").querySelector("span").textContent = `Installer la ${nouvelle}`;
    if (demande && !nouvelle) dire("R.H.O.M.B. est à jour.");
  } catch (e) {
    if (demande) dire(String(e));
  }
};
$("chercher-maj").onclick = () => chercherMaj(true);
$("installer").onclick = async () => {
  $("installer").disabled = true;
  await demander("mettre_a_jour");
  $("installer").disabled = false;
};

// [UII-12]
const demarrer = async () => {
  await listen("etat", (e) => afficher(e.payload));
  await listen("place", (e) => placer(e.payload));
  await listen("adresse", () => {
    $("adresse").focus();
    $("adresse").select();
  });
  await listen("colonne", () => $("colonne").click());
  await listen("favori", () => $("marquer").click());
  await listen("categorie", (e) => ouvrirCategorie(e.payload));
  await listen("proposition", () => montrerOffre());
  await listen("coffre", () => chargerCoffre());
  await listen("maj", (e) => ($("installer").querySelector("span").textContent = `Téléchargement ${e.payload} %`));
  regles = await invoke("reglages");
  peindre();
  new ResizeObserver(mesurer).observe($("page"));
  mesurer();
  ouvrirCategorie(categorie);
  afficher(await invoke("etat"));
  chargerFavoris();
  chargerCoffre();
  placer(await invoke("place"));
  await chargerPapier();
  if (regles.maj_auto) chercherMaj(false);
};
demarrer().catch((e) => dire(String(e)));
