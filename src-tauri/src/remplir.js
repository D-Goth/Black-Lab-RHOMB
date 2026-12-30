const visible = (e) => !e.disabled && !e.readOnly && e.getClientRects().length > 0 && getComputedStyle(e).visibility !== "hidden";
const poser = (e, valeur) => {
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(e, valeur);
  for (const nom of ["input", "change"]) e.dispatchEvent(new Event(nom, { bubbles: true }));
};
const champs = [...document.querySelectorAll("input")].filter(visible);
const mot = champs.find((e) => e.type === "password" && e.autocomplete !== "new-password");
const textes = champs.filter((e) => ["text", "email", "tel"].includes(e.type));
const nom = mot
  ? textes.filter((e) => e.form === mot.form && e.compareDocumentPosition(mot) & 4).pop()
  : textes.find((e) => e.type === "email" || /username|email/.test(e.autocomplete));
if (nom && compte) poser(nom, compte);
if (mot) {
  poser(mot, secret);
  mot.focus();
  return "mot";
}
return nom && compte ? "compte" : "aucun";
