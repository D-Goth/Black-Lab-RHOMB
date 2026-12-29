<p align="center"><img src="src-tauri/icons/icon.png" width="160" alt="Icône de R.H.O.M.B. : deux panneaux de verre fumé séparés par une fente rouge"></p>

# Black-Lab R.H.O.M.B.

**Rust-Hosted, Open, Minimal Browser** : un navigateur web pour Windows, léger à configurer, en verre fumé.

> [!WARNING]
> Prototype. Il sert à vérifier que l'idée tient debout, pas encore à naviguer au quotidien.

## Ce qui fonctionne

- Onglets sur le côté, dans une seule fenêtre, avec mise en veille à la main pour rendre la mémoire.
- Page de nouvel onglet avec recherche et raccourcis en losanges.
- Vidéo détachée dans une petite fenêtre, par un bouton ou en changeant d'onglet.
- Verre fumé calculé à partir de votre fond d'écran, autour des pages et jamais dessus. Teinte, accent, dureté, flou et arrondi se règlent en direct, et l'effet peut être coupé.
- Raccourcis clavier, depuis une page comme depuis l'interface : `Ctrl+T`, `Ctrl+W`, `Ctrl+Maj+T`, `Ctrl+L`, `Ctrl+Tab`, `Ctrl+1` à `Ctrl+9`.
- Onglets rouverts au démarrage, en veille sauf le dernier utilisé.
- Quatre moteurs de recherche au choix.

## Ce qui manque encore

Blocage des publicités et des traqueurs, refus automatique des cookies, favoris, historique, extensions, mots de passe.

## Vie privée

**Microsoft Defender SmartScreen** est actif au premier lancement : il avertit des sites et des téléchargements dangereux, et envoie pour cela des informations à Microsoft ([déclaration de confidentialité](https://aka.ms/privacy)). L'interrupteur se trouve en bas de la colonne des onglets.

**GitHub** est interrogé au démarrage pour savoir si une nouvelle version existe. Cette recherche se coupe dans les réglages, et rien ne s'installe sans votre accord.

Vos onglets ouverts sont gardés sur votre ordinateur, dans `session.json`. L'option se coupe aussi dans les réglages.

R.H.O.M.B. n'a ni compte, ni publicité, ni télémétrie. Les pages sont affichées par **WebView2**, le moteur de Microsoft Edge fourni avec Windows, qui a son propre comportement réseau : il n'a pas encore été mesuré ici.

## Construire

Il faut [Rust](https://rustup.rs) 1.92 ou plus, et Node.js pour l'outil de Tauri.

```
npx @tauri-apps/cli@2 build --bundles nsis
```

Chaque code `[MOD-NN]` des sources est expliqué dans [docs/REFERENCES.md](docs/REFERENCES.md).

## Licence

[GPL-3.0](LICENSE). Police DM Sans sous licence [OFL](web/polices/LICENCE-DM-Sans.txt).
