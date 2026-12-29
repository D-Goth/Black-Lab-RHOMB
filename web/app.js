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
  for (const id of ["arriere", "avant", "recharger", "detacher"]) $(id).disabled = !page;
  if (document.activeElement !== $("adresse") || avant.actif !== etat.actif || avant.interne !== etat.interne) {
    $("adresse").value = page && page.url !== "about:blank" ? page.url : "";
  }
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
    if (await demander("regler", { reglages: regles })) dire("SmartScreen sera actif au prochain démarrage.");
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
const mesurer = () => {
  const r = $("page").getBoundingClientRect();
  invoke("zone", { zone: { x: r.x, y: r.y, largeur: r.width, hauteur: r.height } }).catch(() => {});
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
  await listen("maj", (e) => ($("installer").querySelector("span").textContent = `Téléchargement ${e.payload} %`));
  regles = await invoke("reglages");
  peindre();
  new ResizeObserver(mesurer).observe($("page"));
  mesurer();
  afficher(await invoke("etat"));
  placer(await invoke("place"));
  await chargerPapier();
  if (regles.maj_auto) chercherMaj(false);
};
demarrer().catch((e) => dire(String(e)));
