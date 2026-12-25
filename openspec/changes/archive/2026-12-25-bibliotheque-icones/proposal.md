# Proposition : une bibliothèque d'icônes fournie avec Ortelia

## Why

La boîte d'images montre les SVG du dossier de l'application, mais il faut d'abord les avoir : les trouver ou les dessiner, puis les mettre à une couleur lisible. Ce changement est le deuxième des trois de l'incrément des icônes (`docs/feuille-de-route-annuaire-design.md`) : Ortelia fournit des icônes classées par thème, à choisir avec une couleur et un fond, sans connexion.

## What Changes

- **Onglet « Bibliothèque »** dans la boîte d'images, à côté de « Mes images » (le dossier de l'application) : 354 icônes en 15 thèmes, dont « Espace et observation de la Terre » et « Modélisation (UML) », avec un nom français et un nom anglais, un filtre et une liste des thèmes.
- **Couleur et fond** : onze couleurs lisibles sur les thèmes sombre et clair, ou un code `#rrggbb` ; aucun fond, un carré ou un disque. Les cases montrent l'icône telle qu'elle sera.
- **Choisir** écrit l'image dans le dossier de l'application, sans jamais remplacer un fichier, la déclare et la choisit dans le champ, comme pour un fichier importé. C'est ensuite un SVG ordinaire, qui ne dépend plus de la bibliothèque et se modifie dans un autre programme.
- **Source des dessins** : Fluent UI System Icons de Microsoft (licence MIT) pour l'essentiel ; Material Design Icons de Pictogrammers (licence Apache 2.0) surtout pour l'espace, que Fluent ne couvre pas ; 36 dessins faits pour Ortelia, dont les symboles UML. Les notices sont incluses dans Ortelia et montrées dans la boîte.
- **BREAKING** `app.json` au format 0.35, sans migration : un sélecteur `ImageChooser` a une clé facultative `library`. Sans elle, la boîte n'a pas d'onglet : rien n'est proposé que l'application ne déclare.
- **Mémoire** : les images dessinées par la boîte sont libérées à sa fermeture.

## Capabilities

### New Capabilities

- `icon-library` : icônes fournies avec Ortelia, leurs thèmes, leurs noms, l'image qu'elles donnent avec une couleur et un fond, leur provenance.

### Modified Capabilities

- `image-chooser` : onglets, cases de la bibliothèque, thème, couleur, fond, icône de la bibliothèque choisie, images libérées.
- `app-config` : format 0.35, clé `library` d'un `ImageChooser`.
- `config-schemas` : clé `library` dans le schéma.
- `configuration-editor` : icônes de l'application choisies aussi dans la bibliothèque.
- `ui-texts` : textes de la bibliothèque.
- `ui-snapshots` : capture de la bibliothèque.

## Impact

- `ortelia-service` : données de la bibliothèque et notices (`builtin/icons/`), construction du SVG, écriture dans le dossier ; application de design (clé `library` du sélecteur `icone`).
- `ortelia-config`, `ortelia-model` : clé `library`, sa vérification et son message, `app.model.json`, schéma.
- `ortelia-presentation` : onglets, thème, couleur et fond de la boîte ; noms des icônes dans un fichier de textes par langue.
- `ortelia-ui-egui` : dessin des onglets et des réglages, images libérées.
- L'exécutable grossit d'environ 200 Ko. Aucune dépendance nouvelle.

## Fini quand

Critère de la feuille de route : les icônes de l'annuaire se refont sans JSON. Ce changement y ajoute : et sans posséder un seul SVG.

## Hors périmètre

- Les icônes selon des conditions dans les colonnes d'une table : changement `icones-table`.
- Changer la couleur d'une image déjà dans le dossier : la choisir de nouveau dans la bibliothèque, ou « Modifier… ».
- Superposer deux pictogrammes : les décorations d'une section `icon` le font déjà.
- Une bibliothèque propre à l'utilisateur, ou téléchargée ; un éditeur SVG ; la génération d'images.
- Refaire les icônes de l'annuaire d'exemple et de l'application de design.
