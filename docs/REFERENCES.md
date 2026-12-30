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

## BOU

### BOU-01

Listes de blocage, leur adresse sur GitHub et leur durée de vie en heures. Seules celles d'uBlock Origin ont le droit d'utiliser les scripts « trusted ».

`src-tauri/src/bouclier.rs`

```rust
struct Liste {
```

### BOU-02

Avis sur une requête : elle passe, elle est bloquée, ou un leurre la remplace pour que la page continue de marcher.

`src-tauri/src/bouclier.rs`

```rust
pub enum Verdict {
```

### BOU-03

Lit les listes gardées sur l'ordinateur et prépare le moteur de blocage.

`src-tauri/src/bouclier.rs`

```rust
pub fn charger(&self) -> bool {
```

### BOU-04

Télécharge les listes trop vieilles, en HTTPS et par le proxy s'il y en a un. Une réponse qui n'est pas une liste est ignorée.

`src-tauri/src/bouclier.rs`

```rust
pub async fn actualiser(&self, client: &reqwest::Client) -> Resultat<usize> {
```

### BOU-05

Juge une requête d'après son adresse, la page qui la demande et son genre.

`src-tauri/src/bouclier.rs`

```rust
pub fn juger(&self, adresse: &str, page: &str, genre: &str, methode: &str) -> Verdict {
```

### BOU-06

Prépare les scripts propres à un site, par exemple pour les annonces vidéo. Ils ne s'exécutent que sur l'hôte prévu.

`src-tauri/src/bouclier.rs`

```rust
pub fn script(&self, page: &Url) -> Option<String> {
```

### BOU-07

Éléments à masquer : ceux du site, puis ceux qui correspondent aux classes et aux identifiants vus dans la page.

`src-tauri/src/bouclier.rs`

```rust
pub fn masques(&self, page: &Url) -> Vec<String> {
```

### BOU-08

Lit les conditions `!#if` des listes d'uBlock Origin et ne garde que les règles valables ici.

`src-tauri/src/bouclier.rs`

```rust
fn condition(texte: &str) -> bool {
```

### BOU-09

Leurres et scripts d'uBlock Origin, convertis pour le moteur de Brave.

`src-tauri/src/bouclier.rs`

```rust
struct Brute {
```

### BOU-10

Client de téléchargement, limité à HTTPS.

`src-tauri/src/bouclier.rs`

```rust
fn client(proxy: Option<String>) -> Resultat<reqwest::Client> {
```

### BOU-11

Charge les listes au démarrage, puis vérifie leur âge toutes les heures.

`src-tauri/src/bouclier.rs`

```rust
pub fn demarrer(app: &AppHandle) {
```

## CLA

### CLA-01

Actions déclenchées par le clavier.

`src-tauri/src/clavier.rs`

```rust
pub enum Action {
```

### CLA-02

Raccourcis reconnus. Recharger, chercher dans la page, imprimer, zoomer et `Alt+flèches` sont déjà gérés par WebView2.

`src-tauri/src/clavier.rs`

```rust
fn action(touche: u32, ctrl: bool, maj: bool, alt: bool) -> Option<Action> {
```

### CLA-03

Écoute les touches d'une vue avant la page elle-même. Un script dans la page ne conviendrait pas : le site pourrait l'empêcher.

`src-tauri/src/clavier.rs`

```rust
pub fn ecouter(vue: &Webview, agir: impl Fn(Action) + 'static + Send) -> tauri::Result<()> {
```

## CMD

### CMD-01

Garde commune à toutes les commandes : seule la vue de l'interface peut les appeler. S'ajoute aux droits de `capabilities/cadre.json`.

`src-tauri/src/commandes.rs`

```rust
fn garde(source: &Webview) -> Resultat<AppHandle> {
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

### CMD-10

Cherche une nouvelle version.

`src-tauri/src/commandes.rs`

```rust
pub async fn chercher(webview: Webview) -> Resultat<Reponse> {
```

### CMD-11

Installe la nouvelle version, après avoir enregistré les onglets.

`src-tauri/src/commandes.rs`

```rust
pub async fn mettre_a_jour(webview: Webview) -> Resultat<()> {
```

### CMD-12

Liste les favoris et les dossiers. Refuse, comme toutes les commandes, un appel qui ne vient pas de l'interface.

`src-tauri/src/commandes.rs`

```rust
pub fn favoris(webview: Webview) -> Resultat<Vec<Favori>> {
```

### CMD-13

Ajoute la page active aux favoris, ou la retire si elle y est déjà. Suivent la création d'un dossier, la suppression et le rangement.

`src-tauri/src/commandes.rs`

```rust
pub fn favori(webview: Webview) -> Resultat<bool> {
```

### CMD-14

Rend l'historique par paquets de 100, filtré par le texte cherché. Suit l'oubli d'une page.

`src-tauri/src/commandes.rs`

```rust
pub fn visites(webview: Webview, texte: String, debut: u32) -> Resultat<Vec<Visite>> {
```

### CMD-15

Efface les données des sites, les mots de passe et saisies, ou l'historique. Toute autre demande est refusée.

`src-tauri/src/commandes.rs`

```rust
pub fn effacer(webview: Webview, quoi: String) -> Resultat<()> {
```

### CMD-16

Liste les profils des autres navigateurs trouvés sur l'ordinateur.

`src-tauri/src/commandes.rs`

```rust
pub fn sources(webview: Webview) -> Resultat<Vec<Source>> {
```

### CMD-17

Importe les favoris et l'historique d'un profil. L'interface n'envoie que la clé du profil, jamais un chemin de fichier.

`src-tauri/src/commandes.rs`

```rust
pub fn importer(webview: Webview, cle: String, favoris: bool, visites: bool) -> Resultat<Bilan> {
```

### CMD-18

Ouvre les liens d'un dossier de favoris, sans ses sous-dossiers et au plus 100, en les ajoutant aux onglets ou en les remplaçant.

`src-tauri/src/commandes.rs`

```rust
pub fn deployer(webview: Webview, id: i64, remplacer: bool) -> Resultat<()> {
```

### CMD-19

État du coffre et liste des comptes, sans les mots de passe.

`src-tauri/src/commandes.rs`

```rust
pub struct Vue {
```

### CMD-20

Création, ouverture et fermeture du coffre. Un fil le verrouille après 15 minutes sans usage et prévient l'interface.

`src-tauri/src/commandes.rs`

```rust
fn surveiller(app: AppHandle, tour: u64) {
```

### CMD-21

Ajout, suppression et import. L'interface envoie le texte du fichier CSV, jamais un chemin.

`src-tauri/src/commandes.rs`

```rust
pub fn coffre_ajouter(webview: Webview, site: String, compte: String, mot: String) -> Resultat<()> {
```

### CMD-22

Rend un seul mot de passe à la fois, pour l'afficher, ou le copie sans le faire passer par l'interface.

`src-tauri/src/commandes.rs`

```rust
pub fn coffre_reveler(webview: Webview, id: u64) -> Resultat<String> {
```

### CMD-23

Comptes de la page active et remplissage. L'adresse est lue dans le moteur, pas fournie par l'interface.

`src-tauri/src/commandes.rs`

```rust
pub fn coffre_ici(webview: Webview) -> Resultat<Vue> {
```

### CMD-24

Proposition d'enregistrement en cours, acceptation et oubli.

`src-tauri/src/commandes.rs`

```rust
pub fn proposition(webview: Webview) -> Resultat<Option<Offre>> {
```

### CMD-25

Bilan de la protection pour la page active.

`src-tauri/src/commandes.rs`

```rust
pub struct Etude {
```

## COF

### COF-01

Compte du coffre. Son mot de passe est effacé de la mémoire quand la fiche disparaît.

`src-tauri/src/coffre.rs`

```rust
struct Fiche {
```

### COF-02

Format du fichier : paramètres d'Argon2id, sel, nonce et contenu chiffré.

`src-tauri/src/coffre.rs`

```rust
struct Fichier {
```

### COF-03

Tire la clé du mot de passe principal avec Argon2id. Des paramètres démesurés sont refusés, pour qu'un fichier piégé ne bloque pas l'ordinateur.

`src-tauri/src/coffre.rs`

```rust
fn deriver(mot: &str, sel: &[u8; 16], memoire: u32, passes: u32) -> Resultat<Zeroizing<[u8; 32]>> {
```

### COF-04

Chiffre toutes les fiches avec XChaCha20-Poly1305 et un nonce neuf à chaque écriture. Les paramètres et le sel sont authentifiés avec le contenu.

`src-tauri/src/coffre.rs`

```rust
impl Ouvert {
```

### COF-05

Crée le coffre sans jamais remplacer un coffre existant, ou l'ouvre. Un mauvais mot de passe et un fichier abîmé donnent le même message.

`src-tauri/src/coffre.rs`

```rust
pub fn creer(&self, mot: &str) -> Resultat<u64> {
```

### COF-06

Verrouille le coffre resté sans usage. Le numéro de tour évite qu'un ancien fil ferme un coffre rouvert depuis.

`src-tauri/src/coffre.rs`

```rust
pub fn veiller(&self, tour: u64) -> Option<bool> {
```

### COF-07

Applique un changement sur une copie, l'écrit, puis le retient. Refuse d'écrire si une autre fenêtre a changé le fichier entre-temps.

`src-tauri/src/coffre.rs`

```rust
fn modifier<T>(&self, action: impl FnOnce(&mut Vec<Fiche>) -> Resultat<T>) -> Resultat<T> {
```

### COF-08

Ne donne un mot de passe à une page que si son site correspond.

`src-tauri/src/coffre.rs`

```rust
pub fn pour_la_page(&self, id: u64, page: &Url) -> Resultat<(String, Zeroizing<String>)> {
```

### COF-09

Importe sans jamais remplacer un mot de passe déjà présent, et compte chaque cas.

`src-tauri/src/coffre.rs`

```rust
pub fn importer(&self, texte: &str) -> Resultat<Bilan> {
```

### COF-10

Lit les exports CSV connus d'après leurs titres de colonnes, séparés par des virgules ou des points-virgules.

`src-tauri/src/coffre.rs`

```rust
fn lire_csv(texte: &str) -> Resultat<(Vec<Fiche>, usize)> {
```

### COF-11

Compare le protocole, l'hôte et le port. Seul `www.` est ignoré. Un compte enregistré en HTTPS n'est jamais proposé en HTTP.

`src-tauri/src/coffre.rs`

```rust
fn origine(texte: &str) -> Option<String> {
```

### COF-12

Prépare le remplissage. Le script vérifie l'origine dans la page elle-même : si elle a changé entre-temps, il s'arrête sans rien écrire.

`src-tauri/src/coffre.rs`

```rust
pub fn script(origine: &str, compte: &str, mot: &str) -> Resultat<Zeroizing<String>> {
```

### COF-13

Dit si un compte est déjà connu, et avec quel mot de passe, sans le révéler.

`src-tauri/src/coffre.rs`

```rust
pub fn compare(&self, site: &str, compte: &str, mot: &str) -> Option<bool> {
```

### COF-14

Change le mot de passe principal : nouvelle clé et nouveau sel, avec retour en arrière si l'écriture échoue.

`src-tauri/src/coffre.rs`

```rust
pub fn changer(&self, ancien: &str, nouveau: &str) -> Resultat<()> {
```

## CON

### CON-01

Règles d'Autoconsent, le projet de DuckDuckGo, avec leur index.

`src-tauri/src/consentement.rs`

```rust
struct Index {
```

### CON-02

Choisit les règles communes et celles du site affiché.

`src-tauri/src/consentement.rs`

```rust
fn choisir(url: &str, haut: bool) -> Option<Value> {
```

### CON-03

Script qui refuse les cookies. Il vit dans le monde isolé et ne demande à la page que des lectures prévues par Autoconsent.

`src-tauri/src/consentement.rs`

```rust
pub fn script(url: &str, haut: bool) -> Option<String> {
```

## DON

### DON-01

Base SQLite locale des favoris et de l'historique, protégée par un verrou.

`src-tauri/src/donnees.rs`

```rust
pub struct Donnees(Mutex<Connection>);
```

### DON-02

Arbre de favoris lu dans un autre navigateur, avant son enregistrement.

`src-tauri/src/donnees.rs`

```rust
pub enum Noeud {
```

### DON-03

Ouvre la base et crée les tables. Une base abîmée est mise de côté, jamais supprimée, et remplacée par une base vide.

`src-tauri/src/donnees.rs`

```rust
pub fn ouvrir(fichier: &Path) -> Resultat<Self> {
```

### DON-04

Lit les favoris et les dossiers dans leur ordre d'affichage.

`src-tauri/src/donnees.rs`

```rust
pub fn favoris(&self) -> Resultat<Vec<Favori>> {
```

### DON-05

Ajoute ou retire l'adresse des favoris.

`src-tauri/src/donnees.rs`

```rust
pub fn basculer(&self, titre: &str, url: &str) -> Resultat<bool> {
```

### DON-06

Range un favori ou un dossier dans un autre. Un dossier ne peut pas entrer dans lui-même ni dans l'un de ses sous-dossiers.

`src-tauri/src/donnees.rs`

```rust
pub fn deplacer(&self, id: i64, parent: Option<i64>) -> Resultat<()> {
```

### DON-07

Enregistre les favoris importés dans un dossier au nom du navigateur, sans créer de doublon, et compte les ajouts.

`src-tauri/src/donnees.rs`

```rust
pub fn importer_favoris(&self, source: &str, noeuds: &[Noeud]) -> Resultat<usize> {
```

### DON-08

Ajoute une visite ou augmente le compteur de la page. Seules les adresses web sont retenues.

`src-tauri/src/donnees.rs`

```rust
pub fn visiter(&self, url: &str, titre: &str) -> Resultat<()> {
```

### DON-09

Cherche dans les titres et les adresses, de la page la plus récente à la plus ancienne.

`src-tauri/src/donnees.rs`

```rust
pub fn historique(&self, texte: &str, debut: u32) -> Resultat<Vec<Visite>> {
```

### DON-10

Ajoute l'historique importé sans remplacer une visite plus récente.

`src-tauri/src/donnees.rs`

```rust
pub fn importer_visites(&self, visites: &[Visite]) -> Resultat<usize> {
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

## MAJ

### MAJ-01

Version installée, et nouvelle version s'il y en a une.

`src-tauri/src/maj.rs`

```rust
pub struct Reponse {
```

### MAJ-02

Demande à GitHub le fichier `latest.json`. Sans clé publique dans la configuration, aucune requête ne part.

`src-tauri/src/maj.rs`

```rust
async fn disponible(app: &AppHandle) -> Resultat<Option<Update>> {
```

### MAJ-03

Télécharge, vérifie la signature et lance l'installateur. Une signature fausse arrête tout.

`src-tauri/src/maj.rs`

```rust
pub async fn installer(app: &AppHandle, avant: impl FnOnce()) -> Resultat<()> {
```

## MOT

### MOT-01

Trace du dernier moteur lancé : son numéro de processus, sa date de création, qui évite de le confondre avec un autre, et ses options.

`src-tauri/src/moteur.rs`

```rust
struct Lance {
```

### MOT-02

Attend la fin de l'ancien moteur quand les options ont changé. WebView2 partage un même processus entre deux fenêtres : sans cette attente, une fenêtre rouverte aussitôt pouvait garder les anciennes options, donc naviguer sans le proxy demandé.

`src-tauri/src/moteur.rs`

```rust
pub fn libre(fichier: &Path, options: &str) -> bool {
```

### MOT-03

Note le moteur utilisé par l'interface, avant l'ouverture du premier onglet. Si l'ancien moteur ne se ferme pas, R.H.O.M.B. prévient et s'arrête au lieu de naviguer avec les mauvaises options.

`src-tauri/src/moteur.rs`

```rust
pub fn noter(vue: &Webview, fichier: &Path, options: &str) -> Resultat<()> {
```

### MOT-04

Appels à Windows : ouvrir un processus, lire sa date de création, attendre sa fin, afficher l'avertissement. Les blocs `unsafe` se limitent à ces fonctions ; le processus ouvert est refermé automatiquement.

`src-tauri/src/moteur.rs`

```rust
mod systeme {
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

### ONG-05

Rend l'adresse du dernier onglet fermé, vingt-cinq au plus.

`src-tauri/src/onglets.rs`

```rust
pub fn rouvrir(&mut self) -> Option<String> {
```

### ONG-06

Onglet voisin, en boucle, et onglet par numéro (9 : le dernier).

`src-tauri/src/onglets.rs`

```rust
pub fn voisin(&self, pas: isize) -> Option<u32> {
```

### ONG-07

Reprend les onglets de la session précédente, tous en veille.

`src-tauri/src/onglets.rs`

```rust
pub fn reprendre(&mut self, session: Vec<(String, String)>, rang: usize) {
```

### ONG-08

Déploie un dossier. Les nouveaux onglets naissent en veille, donc sans occuper de mémoire, et une page déjà ouverte n'est pas doublée. Les onglets remplacés rejoignent ceux que `Ctrl+Maj+T` rouvre.

`src-tauri/src/onglets.rs`

```rust
pub fn deployer(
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
pub fn deployer(app: &AppHandle, pages: Vec<(String, String)>, remplacer: bool) -> Resultat<()> {
```

### PAG-11

Envoie les onglets au gardien de session à chaque changement. `retenir_maintenant` écrit tout de suite, à la fermeture.

`src-tauri/src/pages.rs`

```rust
fn retenir(&self) {
```

### PAG-12

Avant de quitter une page, détache la vidéo en cours si le réglage le demande. Un échec est ignoré : la plupart des pages n'ont pas de vidéo.

`src-tauri/src/pages.rs`

```rust
// [PAG-16]
```

### PAG-13

Affiche une page de l'interface (accueil ou réglages) et cache les onglets, qui sont dessinés par-dessus.

`src-tauri/src/pages.rs`

```rust
pub fn montrer(app: &AppHandle, interne: &str) -> Resultat<()> {
```

### PAG-14

Branche les raccourcis sur une vue. L'action part sur un autre fil : elle ne doit pas bloquer le moteur qui l'a signalée.

`src-tauri/src/pages.rs`

```rust
pub fn ecouter_clavier(app: &AppHandle, vue: &Webview) -> Resultat<()> {
```

### PAG-15

Exécute un raccourci.

`src-tauri/src/pages.rs`

```rust
fn agir(app: &AppHandle, action: Action) -> Resultat<()> {
```

### PAG-16

Exécute une action dans le profil des pages. L'interface vit dans un profil privé séparé : sinon WebView2 proposait d'enregistrer le mot de passe principal du coffre. Sans onglet chargé, une vue vide est ouverte le temps de l'action.

`src-tauri/src/pages.rs`

```rust
pub fn dans_le_profil(
```

### PAG-17

Compte des éléments bloqués et refus des cookies, remis à zéro à chaque page.

`src-tauri/src/pages.rs`

```rust
pub struct Compteur {
```

## PON

### PON-01

Messages venus du script isolé d'une page. Tout le reste est refusé.

`src-tauri/src/pont.rs`

```rust
enum Genre {
```

### PON-02

Réponses possibles : jouer un script dans le monde isolé, ou lire une valeur dans la page.

`src-tauri/src/pont.rs`

```rust
enum Suite {
```

### PON-03

Traite un message selon les réglages et les sites exemptés.

`src-tauri/src/pont.rs`

```rust
fn traiter(app: &AppHandle, onglet: u32, texte: &str) -> Vec<Suite> {
```

### PON-04

Branchement sur WebView2. Les blocs `unsafe` se limitent aux appels COM. Le monde isolé `rhomb` partage la page mais pas son JavaScript : un site ne voit ni la liaison, ni les scripts.

`src-tauri/src/pont.rs`

```rust
mod moteur {
```

### PON-05

Filtre chaque requête d'un onglet protégé. L'adresse de la page elle-même n'est jamais bloquée.

`src-tauri/src/pont.rs`

```rust
fn filtrer(
```

### PON-06

Exécute une réponse dans le bon contexte.

`src-tauri/src/pont.rs`

```rust
fn poursuivre(moteur: &ICoreWebView2, contexte: &Value, suite: Suite) -> Result<()> {
```

### PON-07

Installe les scripts d'un site juste avant son chargement et retire ceux du précédent.

`src-tauri/src/pont.rs`

```rust
fn changer_script(
```

## PRE

### PRE-01

Copie un mot de passe en demandant à Windows de l'exclure de l'historique et de la synchronisation, puis vide le presse-papiers après 30 secondes s'il n'a pas changé. Les blocs `unsafe` se limitent aux appels du presse-papiers.

`src-tauri/src/presse.rs`

```rust
pub fn copier(fenetre: &Window, texte: &str) -> Resultat<()> {
```

### PRE-02

Presse-papiers ouvert, refermé automatiquement même en cas d'erreur.

`src-tauri/src/presse.rs`

```rust
struct Presse;
```

## PRO

### PRO-01

Options de WebView2, identiques pour toutes les vues pendant une session (le moteur l'exige). Ce sont celles de Tauri, sans la lecture automatique du son. SmartScreen n'est retiré du moteur que si l'utilisateur l'avait coupé avant le démarrage : même la première page ouverte n'est alors pas vérifiée.

`src-tauri/src/protection.rs`

```rust
pub fn options(reglages: &Reglages) -> String {
```

### PRO-02

Active ou coupe SmartScreen dans une vue, à partir de la prochaine page. Le moteur le laisse actif tant qu'une seule vue le demande : la commande `[CMD-09]` passe donc sur toutes, interface comprise.

`src-tauri/src/protection.rs`

```rust
pub fn regler(vue: &Webview, reglages: &Reglages) -> Resultat<()> {
```

### PRO-03

Valide l'adresse du proxy avant de la passer au moteur : protocole, hôte et port seulement, pour qu'aucune autre option ne puisse s'y glisser.

`src-tauri/src/protection.rs`

```rust
pub fn proxy(texte: &str) -> Option<String> {
```

### PRO-04

Demande au moteur d'effacer les données des sites, ou les mots de passe et les saisies, dans le profil de la vue donnée.

`src-tauri/src/protection.rs`

```rust
pub fn effacer(vue: &Webview, mots_de_passe: bool) -> Resultat<()> {
```

### PRO-05

Exécute une action sur le fil du moteur et attend sa réponse, avec une durée limite. Les blocs `unsafe` de ce fichier appellent l'API de WebView2, qui n'existe pas dans Tauri.

`src-tauri/src/protection.rs`

```rust
pub type Fin = Box<dyn Fn(windows_core::Result<()>)>;
```

## PRP

### PRP-01

Connexion vue dans une page. Son mot de passe reste côté Rust et s'efface après trois minutes.

`src-tauri/src/proposition.rs`

```rust
pub struct Proposition {
```

### PRP-02

Retient une connexion, puis la propose seulement si la page suivante ne redemande pas de mot de passe.

`src-tauri/src/proposition.rs`

```rust
pub fn recevoir(app: &AppHandle, onglet: u32, page: &Url, compte: String, mot: String) {
```

### PRP-03

Offre montrée à l'interface, sans le mot de passe. Un compte déjà identique dans le coffre n'est pas proposé.

`src-tauri/src/proposition.rs`

```rust
pub fn offre(etat: &Etat) -> Option<Offre> {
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

Vérifie puis enregistre les réglages.

`src-tauri/src/reglages.rs`

```rust
pub fn enregistrer(&self, fichier: &Path) -> Resultat<()> {
```

### REG-05

Écrit dans un fichier à part, puis le renomme : une coupure ne laisse pas un fichier à moitié écrit.

`src-tauri/src/reglages.rs`

```rust
pub fn ecrire(fichier: &Path, contenu: &[u8]) -> Resultat<()> {
```

### REG-06

Dit si un site est exempté de protection, avec ou sans `www.`.

`src-tauri/src/reglages.rs`

```rust
pub fn exempte(&self, page: &Url) -> bool {
```

## REP

### REP-01

Profil d'un autre navigateur. Son dossier reste côté Rust et n'est pas envoyé à l'interface.

`src-tauri/src/reprise.rs`

```rust
pub struct Source {
```

### REP-02

Navigateurs reconnus, avec l'emplacement de leurs profils.

`src-tauri/src/reprise.rs`

```rust
const CONNUS: [(&str, &str, &str, Famille); 11] = [
```

### REP-03

Lit les favoris d'un profil.

`src-tauri/src/reprise.rs`

```rust
pub fn favoris(&self) -> Resultat<Vec<Noeud>> {
```

### REP-04

Lit au plus 20 000 pages d'historique, les plus récentes d'abord.

`src-tauri/src/reprise.rs`

```rust
pub fn visites(&self) -> Resultat<Vec<Visite>> {
```

### REP-05

Lit une copie temporaire de la base : le fichier d'origine n'est ni modifié ni bloqué. La copie disparaît après la lecture.

`src-tauri/src/reprise.rs`

```rust
fn avec_copie<T>(
```

### REP-06

Convertit les favoris de la famille Chromium.

`src-tauri/src/reprise.rs`

```rust
fn chromium_favoris(json: &Value) -> Resultat<Vec<Noeud>> {
```

### REP-07

Convertit les favoris de la famille Firefox, en descendant dans les dossiers.

`src-tauri/src/reprise.rs`

```rust
fn firefox_favoris(base: &Connection, parent: Option<i64>, niveau: u8) -> Resultat<Vec<Noeud>> {
```

## SES

### SES-01

Onglets ouverts et onglet actif, gardés dans `session.json`.

`src-tauri/src/session.rs`

```rust
pub struct Session {
```

### SES-02

Relit la session. Un fichier abîmé donne une session vide, et chaque adresse repasse par `[ADR-02]`.

`src-tauri/src/session.rs`

```rust
pub fn lire(fichier: &Path) -> Self {
```

### SES-03

Fil qui écrit la session 600 ms après le dernier changement, et seulement si elle a changé.

`src-tauri/src/session.rs`

```rust
pub fn gardien(fichier: PathBuf) -> Sender<Session> {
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
aside{position:relative;grid-row:1/3;display:flex;flex-direction:column;gap:8px;padding:10px 8px 10px 12px}
```

### STY-05

Zone de la page et accueil en losanges.

`web/style.css`

```css
main{grid-area:2/2;position:relative;margin:0 8px 8px 0}
```

### STY-06

Réglages.

`web/style.css`

```css
#reglages{display:flex;overflow:hidden;container-type:inline-size}
```

### STY-07

Lignes de favoris et de dossiers, avec un retrait selon le niveau.

`web/style.css`

```css
.fav{display:flex;align-items:center;height:36px;border-radius:var(--r);padding-left:calc(var(--n)*14px)}
```

### STY-08

Lignes de comptes et panneau de remplissage dans la colonne.

`web/style.css`

```css
.compte{min-height:52px;display:flex;align-items:center;gap:6px}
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
let mesure = false;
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

### UII-14

Recherche et installation des mises à jour.

`web/app.js`

```js
const chercherMaj = async (demande) => {
```

### UII-15

Favoris : dossiers repliables, étoile de la barre d'adresse, suppression et rangement par glisser-déposer.

`web/app.js`

```js
const compte = (n, un, plusieurs) => `${n.toLocaleString("fr-FR")} ${n > 1 ? plusieurs : un}`;
```

### UII-16

Largeur de la colonne. Glisser le bord la règle, l'amener tout à gauche la cache, un double-clic la remet à sa taille d'origine.

`web/app.js`

```js
const LARGEUR = 264;
```

### UII-17

Catégories des réglages. L'historique et la liste des navigateurs ne se chargent qu'à l'ouverture de leur page.

`web/app.js`

```js
let categorie = "apparence";
```

### UII-18

Page d'historique. Une réponse arrivée après une recherche plus récente est ignorée.

`web/app.js`

```js
let debut = 0;
```

### UII-19

Boutons d'effacement, qui demandent un second clic.

`web/app.js`

```js
for (const b of document.querySelectorAll("[data-effacer]")) {
```

### UII-20

Navigateurs trouvés et import, avec le bilan affiché sur la ligne.

`web/app.js`

```js
const chargerSources = async () => {
```

### UII-21

Enregistrement du proxy et redémarrage.

`web/app.js`

```js
$("former-proxy").onsubmit = async (e) => {
```

### UII-22

Coffre dans les réglages : création, ouverture, recherche, affichage, copie, ajout et suppression. Les champs se vident en quittant la page.

`web/app.js`

```js
let coffre = { existe: false, ouvert: false, comptes: [] };
```

### UII-23

Import CSV, possible seulement après avoir accepté la responsabilité, à chaque fichier.

`web/app.js`

```js
$("accepter").onchange = () => ($("choisir-csv").disabled = !$("accepter").checked);
```

### UII-24

Panneau de la clé : déverrouille le coffre et propose les comptes de la page, sans la quitter.

`web/app.js`

```js
const cacherTrousseau = () => {
```

### UII-25

Panneau qui propose d'enregistrer une connexion, ou de mettre à jour un mot de passe.

`web/app.js`

```js
let offre = null;
```

### UII-26

Bouclier : bilan de la page et coupure par site.

`web/app.js`

```js
const nu = (h) => h.replace(/^www\./, "");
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

Passe par le protocole de développement de WebView2, avec `userGesture` : un script ordinaire n'a pas le droit de détacher une vidéo. Sert aussi au remplissage du coffre. Bloc `unsafe` pour l'appel COM.

`src-tauri/src/video.rs`

```rust
pub fn evaluer(page: &Webview, expression: &str) -> Resultat<String> {
```
