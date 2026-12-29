# Références du code

Chaque code `[MOD-NN]` présent dans les sources est défini ici, avec la première ligne du bloc concerné.
Mise à jour : `python3 scripts/references.py`. Seules les définitions s'écrivent à la main.

## ADR

### ADR-01

Moteurs de recherche proposés, avec l'adresse et le paramètre de chacun.

`src-tauri/src/adresse.rs`

```rust
pub enum Moteur {
```

### ADR-02

Adresses qu'un onglet a le droit d'ouvrir : `http`, `https`, `about:blank` et `blob`. Les hôtes internes de Tauri (`tauri.localhost`, `ipc.localhost`, `asset.localhost`) sont refusés, sinon une page pourrait se faire passer pour l'interface.

`src-tauri/src/adresse.rs`

```rust
pub fn permise(url: &Url) -> bool {
```

### ADR-03

Transforme le texte de la barre d'adresse en adresse ou en recherche. `javascript:`, `file:` et `data:` partent toujours en recherche.

`src-tauri/src/adresse.rs`

```rust
pub fn interpreter(texte: &str, moteur: Moteur) -> Option<Url> {
```

## APP

### APP-01

Position de la fenêtre dans son écran, en pixels logiques. Sert à aligner le fond d'écran flouté derrière le verre.

`src-tauri/src/lib.rs`

```rust
pub struct Place {
```

### APP-02

Crée la fenêtre sans bordure, jamais plus grande que l'écran, et la vue de l'interface, qui occupe toute la fenêtre. Cette vue ne peut pas naviguer ailleurs.

`src-tauri/src/lib.rs`

```rust
fn installer(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
```

### APP-03

Ouvre les adresses passées au lancement, vingt au plus.

`src-tauri/src/lib.rs`

```rust
fn ouvrir_demandees(app: AppHandle) {
```

## CMD

### CMD-01

Garde commune à toutes les commandes : seule la vue de l'interface peut les appeler. S'ajoute aux droits de `capabilities/cadre.json`.

`src-tauri/src/commandes.rs`

```rust
fn garde(source: &Webview) -> Resultat<AppHandle> {
```

### CMD-02

Avant de quitter une page, détache la vidéo en cours si le réglage le demande. Un échec est ignoré : la plupart des pages n'ont pas de vidéo.

`src-tauri/src/commandes.rs`

```rust
fn quitter_page(app: &AppHandle, vers: Option<u32>) {
```

### CMD-03

Ouvre une adresse ou une recherche dans un nouvel onglet.

`src-tauri/src/commandes.rs`

```rust
pub fn ouvrir(webview: Webview, texte: String) -> Resultat<()> {
```

### CMD-04

Change l'adresse de l'onglet affiché, ou en ouvre un s'il n'y en a pas.

`src-tauri/src/commandes.rs`

```rust
pub fn naviguer(webview: Webview, texte: String) -> Resultat<()> {
```

### CMD-05

Reçoit de l'interface le rectangle réservé à la page et y place l'onglet affiché.

`src-tauri/src/commandes.rs`

```rust
pub fn zone(webview: Webview, zone: Zone) -> Resultat<()> {
```

### CMD-06

Affiche une page de l'interface (accueil ou réglages) et cache les onglets, qui sont dessinés par-dessus.

`src-tauri/src/commandes.rs`

```rust
pub fn interne(webview: Webview, page: String) -> Resultat<()> {
```

### CMD-07

Bouton « Détacher la vidéo » : détache ou ramène.

`src-tauri/src/commandes.rs`

```rust
pub fn video(webview: Webview) -> Resultat<bool> {
```

### CMD-08

Réduire, agrandir, fermer : la fenêtre n'a pas de barre de titre Windows.

`src-tauri/src/commandes.rs`

```rust
pub fn fenetre(webview: Webview, action: String) -> Resultat<()> {
```

### CMD-09

Vérifie puis enregistre les réglages. Rien n'est changé en mémoire si l'écriture échoue. Répond `true` si SmartScreen attend un redémarrage pour être actif.

`src-tauri/src/commandes.rs`

```rust
pub fn regler(webview: Webview, reglages: Reglages) -> Resultat<bool> {
```

## ERR

### ERR-01

Erreurs montrées à l'utilisateur, en une phrase.

`src-tauri/src/erreurs.rs`

```rust
pub enum Erreur {
```

### ERR-02

Conversion des erreurs des bibliothèques.

`src-tauri/src/erreurs.rs`

```rust
impl From<std::io::Error> for Erreur {
```

## FND

### FND-01

Copie du fond d'écran que Windows garde pour l'utilisateur.

`src-tauri/src/fond.rs`

```rust
pub fn chemin() -> Option<PathBuf> {
```

### FND-02

Réduit l'image à 960 px : elle est floutée ensuite, la pleine taille ne ferait que coûter de la mémoire.

`src-tauri/src/fond.rs`

```rust
pub fn reduire(fichier: &Path) -> Resultat<Vec<u8>> {
```

## ONG

### ONG-01

Un onglet, tel que l'interface le reçoit.

`src-tauri/src/onglets.rs`

```rust
pub struct Onglet {
```

### ONG-02

Liste des onglets et onglet actif. Un identifiant n'est jamais réutilisé.

`src-tauri/src/onglets.rs`

```rust
pub struct Onglets {
```

### ONG-03

Ferme un onglet. S'il était actif, le suivant prend sa place, sinon le dernier.

`src-tauri/src/onglets.rs`

```rust
pub fn retirer(&mut self, id: u32) -> bool {
```

### ONG-04

Met un onglet en veille, sauf s'il est actif.

`src-tauri/src/onglets.rs`

```rust
pub fn endormir(&mut self, id: u32) -> bool {
```

## PAG

### PAG-01

Rectangle réservé à la page, en pixels logiques.

`src-tauri/src/pages.rs`

```rust
pub struct Zone {
```

### PAG-02

État partagé. Le verrou n'est jamais gardé pendant un appel à une vue : ses événements reprennent le même verrou.

`src-tauri/src/pages.rs`

```rust
pub struct Interieur {
```

### PAG-03

Copie de l'état envoyée à l'interface à chaque changement.

`src-tauri/src/pages.rs`

```rust
pub struct Instantane {
```

### PAG-04

Crée la vue WebView2 d'un onglet : adresses filtrées, titre et chargement suivis, nouvelles fenêtres ouvertes en onglets.

`src-tauri/src/pages.rs`

```rust
fn creer(app: &AppHandle, id: u32, url: Url) -> Resultat<()> {
```

### PAG-05

Ajoute un onglet et l'affiche. Si la vue ne se crée pas, l'onglet est retiré.

`src-tauri/src/pages.rs`

```rust
pub fn ouvrir(app: &AppHandle, url: Url) -> Resultat<()> {
```

### PAG-06

Montre l'onglet actif dans sa zone et cache les autres.

`src-tauri/src/pages.rs`

```rust
pub fn disposer(app: &AppHandle) -> Resultat<()> {
```

### PAG-07

Active un onglet, et recrée sa vue s'il était en veille.

`src-tauri/src/pages.rs`

```rust
pub fn activer(app: &AppHandle, id: u32) -> Resultat<()> {
```

### PAG-08

Ferme un onglet, puis réveille au besoin celui qui prend sa place.

`src-tauri/src/pages.rs`

```rust
pub fn fermer(app: &AppHandle, id: u32) -> Resultat<()> {
```

### PAG-09

Ferme la vue de l'onglet et garde son adresse et son titre : la mémoire est rendue.

`src-tauri/src/pages.rs`

```rust
pub fn endormir(app: &AppHandle, id: u32) -> Resultat<()> {
```

## PRO

### PRO-01

Options de WebView2, identiques pour toutes les vues pendant une session (le moteur l'exige). Ce sont celles de Tauri, sans la lecture automatique du son. SmartScreen n'est retiré du moteur que si l'utilisateur l'avait coupé avant le démarrage : même la première page ouverte n'est alors pas vérifiée.

`src-tauri/src/protection.rs`

```rust
pub fn options(smartscreen: bool) -> &'static str {
```

### PRO-02

Active ou coupe SmartScreen dans une vue, à partir de la prochaine page. Le moteur le laisse actif tant qu'une seule vue le demande : la commande `[CMD-09]` passe donc sur toutes, interface comprise.

`src-tauri/src/protection.rs`

```rust
pub fn regler(vue: &Webview, smartscreen: bool) -> Resultat<()> {
```

## REG

### REG-01

Réglages de l'utilisateur et valeurs de départ.

`src-tauri/src/reglages.rs`

```rust
pub struct Reglages {
```

### REG-02

Contrôle les couleurs et les limites : ces valeurs finissent dans le style de l'interface.

`src-tauri/src/reglages.rs`

```rust
pub fn verifier(&self) -> Resultat<()> {
```

### REG-03

Lit les réglages. Un fichier abîmé est mis de côté (`reglages.json.ancien`), jamais écrasé sans copie.

`src-tauri/src/reglages.rs`

```rust
pub fn charger(fichier: &Path) -> Self {
```

### REG-04

Écrit dans un fichier à part, puis le renomme : une coupure ne laisse pas un fichier à moitié écrit.

`src-tauri/src/reglages.rs`

```rust
pub fn enregistrer(&self, fichier: &Path) -> Resultat<()> {
```

## STY

### STY-01

DM Sans, livrée avec l'application.

`web/style.css`

```css
@font-face{font-family:"DM Sans";src:url(polices/dm-sans-latin-ext-wght-normal.woff2) format("woff2");font-wei
```

### STY-02

Couleurs et mesures, remplacées par les réglages.

`web/style.css`

```css
:root{--accent:#ff1654;--sur:#fff;--teinte:#0e0e10;--durete:58%;--flou:24px;--r:12px;--rg:17px;--texte:#fff;--
```

### STY-03

Verre fumé : fond d'écran flouté, voile de teinte, liseré nacré. `.net` coupe l'effet.

`web/style.css`

```css
#decor{position:fixed;inset:0;z-index:-2;overflow:hidden;background:linear-gradient(135deg,#34323a,#121115 60%
```

### STY-04

Colonne des onglets et barre du haut.

`web/style.css`

```css
aside{grid-row:1/3;display:flex;flex-direction:column;gap:8px;padding:10px 8px 10px 12px}
```

### STY-05

Zone de la page et accueil en losanges.

`web/style.css`

```css
main{position:relative;margin:0 8px 8px 0}
```

### STY-06

Réglages.

`web/style.css`

```css
#reglages{overflow:auto;padding:22px 28px;scrollbar-width:thin}
```

## UII

### UII-01

Message passager, et appel d'une commande avec affichage de l'erreur.

`web/app.js`

```js
let minuteur;
```

### UII-02

Ligne d'un onglet. Le titre vient d'une page : il est posé en texte, jamais en HTML.

`web/app.js`

```js
const ligne = (o) => {
```

### UII-03

Applique l'état reçu. L'adresse n'est pas remplacée pendant la saisie.

`web/app.js`

```js
const afficher = (nouveau) => {
```

### UII-04

Saisie d'une adresse et boutons de la barre.

`web/app.js`

```js
const envoyer = (champ, commande) => (e) => {
```

### UII-05

Raccourcis Ctrl+T, Ctrl+L et Ctrl+W, quand le clavier est dans l'interface.

`web/app.js`

```js
addEventListener("keydown", (e) => {
```

### UII-06

Raccourcis de l'accueil, en losanges imbriqués : quatre puis trois.

`web/app.js`

```js
const RACCOURCIS = [
```

### UII-07

Clarté d'une couleur, et thèmes, accents et teintes proposés.

`web/app.js`

```js
const clarte = (c) => {
```

### UII-08

Applique les réglages à l'interface. Une teinte claire passe le texte en noir et garde au moins 60 % de dureté.

`web/app.js`

```js
const peindre = () => {
```

### UII-09

Change un réglage tout de suite, et l'enregistre 250 ms après le dernier geste.

`web/app.js`

```js
let differe;
```

### UII-10

Aligne et charge le fond d'écran.

`web/app.js`

```js
const placer = (p) => {
```

### UII-11

Envoie au programme la place réservée à la page.

`web/app.js`

```js
const mesurer = () => {
```

### UII-12

Démarrage de l'interface.

`web/app.js`

```js
const demarrer = async () => {
```

### UII-13

Gèle le prototype commun, pour l'interface seulement. L'option `freezePrototype` de Tauri le gelait aussi dans les pages web, ce qui empêchait YouTube de charger. L'API complète de Tauri n'est plus injectée non plus : l'interface parle directement au pont interne.

`web/app.js`

```js
Object.freeze(Object.prototype);
```

## VID

### VID-01

Script joué dans la page : prend la plus grande vidéo. Au départ d'un onglet, seulement une vidéo en lecture et avec du son.

`src-tauri/src/video.rs`

```rust
fn script(mode: Mode) -> String {
```

### VID-02

Lit la réponse du moteur.

`src-tauri/src/video.rs`

```rust
fn lire(reponse: &str) -> Resultat<bool> {
```

### VID-03

Passe par le protocole de développement de WebView2, avec `userGesture` : un script ordinaire n'a pas le droit de détacher une vidéo. Seul bloc `unsafe` du programme, pour l'appel COM.

`src-tauri/src/video.rs`

```rust
pub fn detacher(page: &Webview, mode: Mode) -> Resultat<bool> {
```
