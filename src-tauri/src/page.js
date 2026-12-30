(() => {
  if (!/^https?:$/.test(location.protocol)) return;
  const haut = window.top === window;
  const dire = (message) => rhombe(JSON.stringify({ url: location.href, haut, ...message }));
  let feuille = null;
  globalThis.masquer = (liste) => {
    if (!feuille) feuille = new CSSStyleSheet();
    if (!document.adoptedStyleSheets.includes(feuille)) document.adoptedStyleSheets = [...document.adoptedStyleSheets, feuille];
    for (const choix of liste) {
      try {
        feuille.insertRule(`${choix}{display:none!important}`);
      } catch {}
    }
  };
  dire({ genre: "debut" });
  if (!haut) return;

  const vues = { classes: new Set(), ids: new Set() };
  const relever = () => {
    const neuves = { classes: [], ids: [] };
    const noter = (sorte, nom) => {
      if (!nom || nom.length > 200 || vues[sorte].has(nom) || vues[sorte].size > 20000) return;
      vues[sorte].add(nom);
      neuves[sorte].push(nom);
    };
    for (const e of document.querySelectorAll("[class],[id]")) {
      for (const nom of e.classList) noter("classes", nom);
      if (typeof e.id === "string") noter("ids", e.id);
    }
    if (neuves.classes.length || neuves.ids.length) dire({ genre: "noms", ...neuves });
  };
  let prevu = 0;
  const bientot = () => {
    if (!prevu) prevu = setTimeout(() => ((prevu = 0), relever()), 700);
  };
  document.addEventListener("DOMContentLoaded", () => {
    relever();
    new MutationObserver(bientot).observe(document.documentElement, { childList: true, subtree: true });
  });

  const visible = (e) => e.isConnected && e.getClientRects().length > 0 && getComputedStyle(e).visibility !== "hidden";
  let nom = "";
  let candidat = null;
  let guet = 0;
  const conclure = (genre) => {
    dire({ genre });
    candidat = null;
    clearInterval(guet);
  };
  const demande = () => [...document.querySelectorAll("input[type=password]")].some(visible);
  document.addEventListener("DOMContentLoaded", () => setTimeout(() => candidat || dire({ genre: demande() ? "abandon" : "confirme" }), 800));
  const retenir = () => {
    const mots = [...document.querySelectorAll("input[type=password]")].filter((e) => visible(e) && e.value);
    if (!mots.length) return;
    const neuf = mots.find((e) => e.autocomplete === "new-password");
    const champ = neuf || (mots.length > 2 ? mots[1] : mots[0]);
    const avant = [...document.querySelectorAll("input")]
      .filter((e) => ["text", "email", "tel"].includes(e.type) && e.form === champ.form && visible(e) && e.value && e.compareDocumentPosition(champ) & 4)
      .pop();
    candidat = champ;
    dire({ genre: "compte", compte: (avant ? avant.value : nom).slice(0, 500), mot: champ.value.slice(0, 1000) });
    const debut = Date.now();
    clearInterval(guet);
    guet = setInterval(() => {
      if (!visible(candidat)) conclure("confirme");
      else if (Date.now() - debut > 20000) conclure("abandon");
    }, 300);
  };
  const vrai = (action) => (e) => e.isTrusted && action(e);
  document.addEventListener("submit", vrai(retenir), true);
  document.addEventListener("click", vrai((e) => e.target.closest?.("button,input[type=submit],[role=button]") && retenir()), true);
  document.addEventListener("keydown", vrai((e) => e.key === "Enter" && retenir()), true);
  document.addEventListener(
    "change",
    vrai((e) => {
      if (e.target.matches?.("input[type=email],input[autocomplete~=username]")) nom = e.target.value;
    }),
    true,
  );
})();
