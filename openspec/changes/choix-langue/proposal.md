# Proposition : choix-langue

## Why

Ortelia s'affiche aujourd'hui dans une seule langue, la première de `languages`, et mélange deux langues :
- les textes propres à Ortelia (titres des boîtes, boutons, « Filtrer », barre d'état) sont des constantes en français ;
- quelques phrases assemblées par la présentation (« missing label », « 5 more errors ») sont en anglais ;
- le titre de la fenêtre est un texte écrit en clair dans `app.json`, jamais traduit.

L'utilisateur ne peut ni choisir sa langue, ni retrouver celle de son système.

Ce changement donne à l'application **une langue courante**, choisie au démarrage puis modifiable à tout moment par un menu. Il met en place le **mécanisme de traduction** des textes d'Ortelia, Fluent, avec un catalogue français et un catalogue anglais. Tout ce que la présentation affiche elle-même passe désormais par ces catalogues.

C'est le premier des deux changements de l'**incrément 4** de `docs/feuille-de-route-annuaire.md` (« Choix de la langue ») :
1. `choix-langue` (celui-ci) : la langue courante, son choix et son changement, le mécanisme de traduction, et les textes propres à Ortelia ;
2. `messages-traduits` (à venir) : les erreurs, avertissements et diagnostics des couches basses (configuration, modèle, données, système) passent par les mêmes catalogues.

Le critère « Fini quand » de l'incrément est : **l'application s'affiche en français ou en anglais, et tous les libellés et messages affichés sont traduits, erreurs à l'ouverture comprises**. Ce changement le remplit pour les libellés, les textes d'Ortelia et le titre de la fenêtre. Les messages d'erreur viendront avec `messages-traduits`.

## What Changes

- **Langue courante** (`ortelia-presentation`) :
  - **une seule langue courante** pour toute l'application : libellés de `app.json`, textes d'Ortelia et conventions des valeurs (virgule décimale, noms des mois) ;
  - **au démarrage**, c'est la langue choisie par l'utilisateur et enregistrée, si l'application la propose encore. Sinon, c'est la première langue préférée du système que l'application propose : d'abord le code exact (`fr-CA`), puis la langue seule (`fr-CA` donne `fr`). Sinon, c'est la première de `languages` ;
  - les langues du système sont lues par l'exécutable (crate `sys-locale`) et transmises à la présentation. Les tests, les captures et les mesures ouvrent les applications sans elles, ce qui les garde indépendants du poste qui les lance.
- **Menu de la langue** :
  - une barre de menus en haut de la fenêtre, avec le menu « Affichage », puis le sous-menu « Langue » ;
  - le sous-menu propose les langues de `languages`, chacune dans son propre nom (`Français`, `English`), et coche la langue courante. Avec une seule langue, il est grisé ;
  - pas de barre de menus pour une application qui n'a pas pu s'ouvrir.
- **Changement de langue à chaud** :
  - tout ce qui dépend de la langue est recalculé tout de suite : en-têtes, littéraux, valeurs, libellés et titres des formulaires, titre de la fenêtre, textes d'Ortelia et avertissements des libellés manquants ;
  - le tri, le texte du filtre, l'ordre et la largeur des colonnes, les parts des splits, la sélection et l'objet montré par le formulaire ne changent pas ;
  - le filtre est refait sur les textes affichés dans la nouvelle langue.
- **Textes propres à Ortelia, par Fluent** :
  - deux catalogues, `fr.ftl` et `en.ftl`, inclus dans l'exécutable ;
  - les textes d'Ortelia sont en français pour une langue courante française (`fr`, `fr-CA`…), et en anglais pour toute autre langue ;
  - les pluriels suivent les règles de chaque langue : « 1 avertissement », « 3 avertissements » ;
  - un test vérifie que les deux catalogues ont les mêmes messages, avec les mêmes paramètres ;
  - les détails des erreurs des couches basses restent en anglais jusqu'à `messages-traduits`. Seul leur cadre est traduit, par exemple le nom de la source et « 5 autres erreurs ».
- **`app.json` au format 0.8** (**BREAKING** : le format 0.7 est refusé, sans migration, comme à chaque version) :
  - `window.title` devient une **clé de libellé**, cherchée dans la langue courante comme un titre de groupe. Un libellé absent s'affiche `#clé#`, avec un avertissement ;
  - sans `title`, le titre reste le `name` de l'application, non traduit.
- **État de session** : la langue choisie par l'utilisateur est enregistrée dans `app.session.json` (nouvelle clé facultative `language`, format toujours en version `"1"`). Une langue que l'application ne propose plus est ignorée. Une application dont l'utilisateur n'a jamais choisi la langue n'en enregistre aucune, et continue de suivre le système.
- **Application qui ne s'ouvre pas** : la boîte d'erreur est dans la langue enregistrée, si Ortelia la connaît, sinon dans la première langue du système qu'Ortelia connaît, sinon en anglais.
- **Journal, sortie d'erreur et ligne de commande** : en anglais, quelle que soit la langue choisie.
- **Annuaire** : `examples/annuaire/app.json` passe au format 0.8, avec le titre `annuaire.titre` (`Annuaire`, `Directory`).
- **Captures** : `main_window` et `form` renouvelées avec la barre de menus, et une nouvelle capture `main_window_en` de l'annuaire en anglais.

### Hors périmètre

- **La traduction des erreurs, avertissements et diagnostics des couches basses** (`ConfigError`, `ModelError`, `LoadError`…), des messages de serde_json et du système : changement `messages-traduits`.
- **Une préférence de langue commune à toutes les applications**, rangée dans le dossier de l'utilisateur : elle viendra avec l'état propre à chaque utilisateur. D'ici là, la langue du système joue ce rôle.
- **D'autres langues pour les textes d'Ortelia** que le français et l'anglais, et leur chargement depuis un fichier sans recompiler.
- **La traduction de `name`**, qui reste le titre par défaut, non traduit.
- **Des formats régionaux distincts de la langue** (une interface en anglais avec des dates à la française) : les conventions des valeurs suivent la langue courante.
- **La ligne de commande traduite** (`--help`, erreurs d'arguments).
- **D'autres menus** (Fichier, Édition) : ils viendront avec l'édition, à l'incrément 5.

## Capabilities

### New Capabilities
- `ui-language` : la langue courante de l'application. Il couvre :
  - la langue au démarrage (choix enregistré, langues du système, première langue) et le rapprochement des codes ;
  - les langues du système transmises par l'exécutable ;
  - le menu de la langue et le nom de chaque langue ;
  - le changement de langue à chaud, et ce qu'il garde ;
  - la langue d'une application qui ne s'ouvre pas.
- `ui-texts` : les textes propres à Ortelia. Il couvre :
  - les catalogues français et anglais ;
  - le choix du catalogue selon la langue courante ;
  - les pluriels ;
  - les catalogues complets et sans marques invisibles ;
  - le journal et la sortie d'erreur en anglais.

### Modified Capabilities
- `labels` : libellés cherchés dans la langue courante, et non plus dans la première de `languages` ; avertissements des libellés manquants recalculés à chaque changement de langue ; clé du titre de la fenêtre, libre comme celles des formulaires.
- `app-config` : format 0.8 ; titre de la fenêtre donné par une clé de libellé.
- `session-state` : la langue choisie par l'utilisateur est enregistrée puis restaurée ; une langue que l'application ne propose plus est ignorée ; nouvel exemple de clé inconnue (la clé `language` prise jusqu'ici comme exemple devient connue).
- `app-launch` : titre de la fenêtre principale dans la langue courante, et titre de la fenêtre native qui suit un changement de langue.
- `ui-snapshots` : barre de menus dans la capture de la fenêtre principale, et nouvelle capture de l'annuaire en anglais.

## Impact

- `ortelia-config` :
  - `APP_FORMAT_VERSION` passe à `0.8` ;
  - le titre de la fenêtre devient une clé de libellé (`CheckedWindow`), comptée parmi les clés citées, qui peuvent être libres.
- `ortelia-presentation` :
  - nouveau module des textes d'Ortelia : messages, catalogues Fluent `locales/fr.ftl` et `locales/en.ftl` ;
  - nouveau module de la langue : langue de départ, rapprochement des codes, noms des langues ;
  - `AppState` : langue courante et langue choisie, intention `SetLanguage`, textes recalculés au changement de langue, avertissements et erreurs gardés sous forme structurée, barre de menus fournie à l'interface ;
  - `AppState::open_with_session` reçoit les langues du système ;
  - mise à jour des libellés dans `TableView`, `FormView` et l'arbre de disposition ;
  - `session` : clé `language` ;
  - les constantes `FILTER_HINT` et `CLEAR_FILTER` disparaissent : leurs textes viennent du catalogue.
- `ortelia-ui-egui` :
  - barre de menus (`egui::MenuBar` dans un `Panel::top`) ;
  - titre de la fenêtre native mis à jour par `ViewportCommand::Title` ;
  - textes de la table et des boîtes lus dans la présentation.
- `ortelia` : lecture des langues du système, transmises à la présentation, et journalisées avec la langue retenue.
- Dépendances :
  - `fluent-bundle` 0.16.0 et `unic-langid` 0.9.6 dans `ortelia-presentation` ;
  - `sys-locale` 0.3.2 dans `ortelia`.

  Toutes sous licence MIT ou Apache-2.0, sans bibliothèque d'interface.
- Tests :
  - présentation : langue de départ, rapprochement, noms des langues, changement à chaud, catalogues, état de session ;
  - egui_kittest : menu de la langue, textes traduits, titre de la fenêtre native ;
  - captures `main_window`, `form` et `main_window_en` ;
  - tous les textes `app.json` des tests passent au format 0.8.
- Fichiers :
  - `examples/annuaire/app.json` ;
  - `schemas/app.schema.json`, régénéré pour la description de `title`. Le schéma lui-même ne change pas : c'est toujours un texte ;
  - les captures de `crates/ortelia-ui-egui/tests/snapshots/`.
- Documents :
  - `CLAUDE.md` : état du projet, format 0.8, conventions egui (barre de menus, titre de la fenêtre) ;
  - `docs/feuille-de-route-annuaire.md` : changement 1 de l'incrément 4 fait ;
  - `docs/architecture-couches.md` : la langue courante unique, et les textes d'Ortelia par Fluent, rendus par la présentation.
