<p align="center"><img src="src-tauri/icons/icon.png" width="160" alt="Icône de R.H.O.M.B. : deux panneaux de verre fumé séparés par une fente rouge"></p>

# Black-Lab R.H.O.M.B.

**Rust-Hosted, Open, Minimal Browser** : un navigateur web pour Windows, léger à configurer, en verre fumé.

> [!WARNING]
> Prototype. Il sert à vérifier que l'idée tient debout, pas encore à naviguer au quotidien.

## Ce qui fonctionne

- Onglets sur le côté, dans une seule fenêtre, avec mise en veille à la main pour rendre la mémoire.
- Colonne réglable à la souris, que `Ctrl+B` cache et ramène.
- Favoris en dossiers au-dessus des onglets, historique avec recherche.
- Dossier ouvert en un clic : ses liens s'ajoutent aux onglets ou les remplacent. Seul le premier se charge, les autres attendent en veille.
- Import des favoris et de l'historique de Chrome, Edge, Brave, Vivaldi, Chromium, Opera, Opera GX, Firefox, Zen, LibreWolf et Waterfox.
- Coffre de mots de passe chiffré, avec import CSV de Chrome, Edge, Firefox, Zen, Bitwarden ou KeePassXC, remplissage au clic et proposition d'enregistrer vos nouvelles connexions.
- Mots de passe et formulaires remplis par le moteur, si vous l'activez pour les mots de passe.
- Publicités et traqueurs bloqués avec les listes d'uBlock Origin, EasyList, EasyPrivacy et Liste FR. Le bouclier montre le bilan et se coupe site par site.
- Bandeaux de cookies refusés à votre place.
- Proxy SOCKS5 ou HTTP pour les pages.
- Page de nouvel onglet avec recherche et raccourcis en losanges.
- Vidéo détachée dans une petite fenêtre, par un bouton ou en changeant d'onglet.
- Verre fumé calculé à partir de votre fond d'écran, autour des pages et jamais dessus. Teinte, accent, dureté, flou et arrondi se règlent en direct, et l'effet peut être coupé.
- Raccourcis clavier, depuis une page comme depuis l'interface : `Ctrl+T`, `Ctrl+W`, `Ctrl+Maj+T`, `Ctrl+L`, `Ctrl+Tab`, `Ctrl+1` à `Ctrl+9`, `Ctrl+B`, `Ctrl+D`, `Ctrl+H`.
- Onglets rouverts au démarrage, en veille sauf le dernier utilisé.
- Quatre moteurs de recherche au choix.

## Ce qui manque encore

Extensions, gestion des téléchargements et des permissions.

## Vie privée

**Microsoft Defender SmartScreen** est actif au premier lancement : il avertit des sites et des téléchargements dangereux, et envoie pour cela des informations à Microsoft ([déclaration de confidentialité](https://aka.ms/privacy)). L'interrupteur se trouve en bas de la colonne des onglets.

**GitHub** est interrogé au démarrage pour savoir si une nouvelle version existe. Cette recherche se coupe dans les réglages, et rien ne s'installe sans votre accord.

**Les listes de blocage** viennent aussi de GitHub, plusieurs fois par jour. Aucune adresse visitée n'est envoyée : tout le tri se fait sur votre ordinateur. Comme dans uBlock Origin, ces listes peuvent ajouter des scripts à certains sites, par exemple contre les annonces vidéo.

Vos onglets ouverts sont gardés sur votre ordinateur, dans `session.json`. L'option se coupe aussi dans les réglages.

Vos favoris et votre historique sont dans `donnees.sqlite`, sur votre ordinateur, sans chiffrement. L'historique se coupe et s'efface dans les réglages.

**Le coffre** (`coffre.json`) est chiffré avec XChaCha20-Poly1305. Sa clé vient de votre mot de passe principal, par Argon2id (64 Mio, 3 passes). Il se verrouille à la fermeture et après 15 minutes sans usage. Un compte n'est proposé que sur son site exact, et rien n'est rempli sans un clic. Le coffre ne protège pas d'un programme malveillant déjà actif dans votre session pendant qu'il est ouvert. Un mot de passe principal oublié ne se récupère pas.

**Import CSV** : ce fichier contient vos mots de passe en clair et vous l'importez sous votre responsabilité. Supprimez-le ensuite. R.H.O.M.B. ne lit pas directement les mots de passe des autres navigateurs.

**Le moteur** n'enregistre des mots de passe que si vous l'activez. WebView2 les garde alors dans son propre dossier.

**Le proxy** ne concerne que R.H.O.M.B., pas le reste de l'ordinateur. Ce n'est pas un VPN.

R.H.O.M.B. n'a ni compte, ni publicité, ni télémétrie. Les pages sont affichées par **WebView2**, le moteur de Microsoft Edge fourni avec Windows, qui a son propre comportement réseau : il n'a pas encore été mesuré ici.

## Construire

Il faut [Rust](https://rustup.rs) 1.92 ou plus, et Node.js pour l'outil de Tauri.

```
npx @tauri-apps/cli@2 build --bundles nsis
```

Chaque code `[MOD-NN]` des sources est expliqué dans [docs/REFERENCES.md](docs/REFERENCES.md).

## Licence

[GPL-3.0](LICENSE). Blocage : moteur [adblock-rust](https://github.com/brave/adblock-rust) (MPL-2.0), scripts d'[uBlock Origin](https://github.com/gorhill/uBlock) (GPL-3.0) repris de [Ghostery](https://github.com/ghostery/adblocker) (MPL-2.0). Cookies : [Autoconsent](https://github.com/duckduckgo/autoconsent) 19.6.0 (MPL-2.0). Police DM Sans sous licence [OFL](web/polices/LICENCE-DM-Sans.txt).
