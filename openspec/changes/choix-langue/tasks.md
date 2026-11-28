# Tâches : choix-langue

Chaque tâche laisse le workspace compilable et les tests au vert. Les commandes se lancent dans WSL2, avec `CARGO_TARGET_DIR=~/target/ortelia`.

## 1. Format 0.8 de `app.json` (`ortelia-config`)

- [x] 1.1 Passer au format 0.8, avec le titre de la fenêtre en clé de libellé (design.md, D9) :
  - `APP_FORMAT_VERSION` à `0.8`, et tous les textes `app.json` des tests de `"0.7"` à `"0.8"` ;
  - documentation de `WindowDef::title` : une clé de libellé ;
  - `CheckedWindow::title` devient `Option<String>`, la clé. `check_labels` compte cette clé parmi les clés citées, qui peuvent être libres ;
  - dans `AppState::opened`, le titre devient `lookup.key(clé)`, sinon `CheckedApp::name`, toujours dans la première langue ;
  - `examples/annuaire/app.json` au format 0.8, avec `"title": "annuaire.titre"`, et les libellés `Annuaire` en français et `Directory` en anglais.

  Vérifier :
  - un test par scénario des exigences « Contenu de `app.json` », « Version du format » et « Fenêtre » du delta d'`app-config` ;
  - un test par scénario des exigences de `labels` qui portent sur le titre : « Clé libre du titre de la fenêtre », « Titre de la fenêtre manquant » et « Clé du titre de la fenêtre ». Le premier passe par `LabelLookup` en anglais, en attendant le changement de langue ;
  - le scénario « Textes de la fenêtre principale » d'`app-launch` donne toujours `Annuaire` ;
  - tous les tests existants passent, captures comprises.
- [x] 1.2 Régénérer les schémas (`cargo xtask gen-schemas`), pour la nouvelle description de `title`. Vérifier : `cargo xtask gen-schemas --check` se termine avec le code 0, et `examples/annuaire/app.json` est valide pour `schemas/app.schema.json`.

## 2. Catalogues des textes d'Ortelia (`ortelia-presentation`)

- [x] 2.1 Relire dans Context7 et dans les sources du registre Cargo l'API de `fluent-bundle` 0.16.0 et d'`unic-langid` 0.9.6 que cite design.md (D3), et corriger design.md en cas d'écart. Puis :
  - ajouter les deux dépendances au `Cargo.toml` racine, avec leur version, et à `ortelia-presentation` ;
  - écrire le module `texts` : `Message`, `TextLanguage`, `Catalog`, `set_use_isolating(false)` ;
  - écrire `locales/fr.ftl` et `locales/en.ftl`, avec les textes de l'exigence « Textes propres à Ortelia traduits » d'`ui-texts` : titres et boutons des boîtes, indication et bouton du filtre, barre d'état, suite d'une liste, menu et sous-menu, libellé manquant, ligne d'une source, autres erreurs, autres diagnostics.

  Vérifier :
  - les trois tests des catalogues de design.md (D3) : mêmes identifiants dans les deux fichiers, exemples rendus sans erreur et sans U+2068 ni U+2069, aucun message inutilisé ;
  - un test par scénario des exigences « Pluriels selon la langue » et « Catalogues complets » d'`ui-texts`, au niveau du catalogue ;
  - `cargo xtask check-layers` se termine avec le code 0.
- [x] 2.2 Faire passer les textes d'`AppState` par le catalogue (design.md, D5) :
  - `Warning` et `SourceProblem`, gardés sous forme structurée ;
  - `UiTexts` et `refresh_texts`, appelé à l'ouverture ;
  - `DialogViewModel` avec un titre et un bouton empruntés (`&str`) ;
  - `FILTER_HINT` et `CLEAR_FILTER` remplacés par `AppState::texts()`, que lit `ortelia-ui-egui`.

  La langue reste la première de `languages`. Les tests qui attendaient les anciennes lignes anglaises (`missing label …`) attendent les nouvelles, en français.

  Vérifier :
  - un test par scénario en français des exigences « Textes propres à Ortelia traduits », « Textes des boîtes et de la barre d'état », « Pluriels selon la langue » et « Cadres des avertissements et des erreurs traduits » d'`ui-texts` ;
  - le scénario « Libellé manquant journalisé » d'`ui-texts`, sérialisé avec les autres tests du journal (`lock_log_tests`) ;
  - tous les tests de l'interface et les captures passent sans changement d'image.

## 3. Langue au démarrage (`ortelia-presentation`, `ortelia`)

- [x] 3.1 Écrire le module `language` (design.md, D1 et D8) : `closest`, `initial`, `is_french` (appelé par `Conventions::of`, sans changer son comportement), la langue des textes sans application, et la table des noms. Vérifier : un test par scénario des exigences « Rapprochement des codes de langue » et « Nom des langues » d'`ui-language`, et les scénarios de « Langue au démarrage » au niveau de `initial`.
- [x] 3.2 Donner une langue courante à `AppState` (design.md, D1, D4 et D10) :
  - `language`, `chosen_language` et `TextLanguage`, et l'accesseur `AppState::language()` ;
  - la clé `language` de `SessionFile`, lue seulement pour l'instant ;
  - `open_with_session(path, system)`, qui lit le fichier d'état avant d'ouvrir l'application, puis restaure le reste depuis le même `SessionFile` ;
  - la langue des textes d'une application qui ne s'ouvre pas ;
  - `AppState::open` sans langue du système.

  Les appels existants d'`open_with_session` passent `&[]`.

  Vérifier, sur des copies de l'annuaire dans un dossier temporaire :
  - un test par scénario des exigences « Langue au démarrage », « Ouverture sans état de session » et « Langue d'une application qui ne s'ouvre pas » d'`ui-language` ;
  - les scénarios « Libellés manquants de la langue retrouvée seulement » et « Langue qui n'est plus proposée » (pour la langue courante) du delta de `session-state` ;
  - tous les tests de l'état de session existants passent.
- [x] 3.3 Dans `ortelia`, ajouter `sys-locale` 0.3.2 (`Cargo.toml` racine et `crates/ortelia`), passer ses langues à `open_with_session`, et journaliser les langues du système et la langue courante (design.md, D2). Vérifier :
  - le scénario « Langues journalisées » d'`ui-language`, par un test de `crates/ortelia/tests/startup.rs` sous Linux, avec `LANG=en_US.UTF-8` et sans `LANGUAGE`, `LC_ALL` ni `LC_MESSAGES` ;
  - le scénario « Ouverture impossible en français » d'`ui-texts`, dans le même fichier ;
  - `cargo xtask check-layers` se termine avec le code 0.

## 4. Changement de langue dans la présentation (`ortelia-presentation`)

- [x] 4.1 Ajouter l'intention `SetLanguage` et la mise à jour des libellés (design.md, D6) :
  - `TableView::relabel`, `FormView::relabel` et `LayoutNode::relabel`. `new` appelle `relabel`, pour une seule voie de calcul des libellés ;
  - titre de la fenêtre, libellés manquants remplacés, puis `refresh_texts` ;
  - `chosen_language` mis à jour.

  Vérifier :
  - un test par scénario des exigences « Une seule langue courante », « Changement de langue à chaud » et « État de l'affichage gardé au changement de langue » d'`ui-language` ;
  - un test par scénario des exigences « Langue courante » et « Libellés manquants recalculés au changement de langue » du delta de `labels` ;
  - le scénario « Titre en anglais » d'`app-launch` ;
  - un test par scénario en anglais d'`ui-texts`, dont « Catalogue selon la langue courante », qui demande une petite application de test en `fr-CA` et une autre en `de` ;
  - un changement de langue vers la langue courante, ou vers une langue que `languages` n'a pas, ne recalcule rien : le nombre de calculs des lignes (`row_computations`) ne change pas.
- [x] 4.2 Enregistrer la langue choisie : `AppState::session()` écrit `chosen_language` (design.md, D10). Vérifier :
  - un test par scénario des exigences « Langue choisie enregistrée » et « Langue restaurée à l'ouverture » du delta de `session-state`, sur des copies de l'annuaire ;
  - le scénario « Clé inconnue » modifié, avec la clé `theme`.
- [x] 4.3 Fournir le menu de la langue : `MenuViewModel`, `LanguageItem` et `AppState::menu()` (design.md, D7). Vérifier : un test par scénario de l'exigence « Menu de la langue » d'`ui-language`, au niveau de la présentation.

## 5. Interface (`ortelia-ui-egui`)

- [x] 5.1 Relire dans les sources d'egui et d'egui_kittest 0.37.0 les points de l'API cités par design.md (D7 et D9), et la façon d'ouvrir un sous-menu dans un test sans écran. Corriger design.md en cas d'écart. Puis dessiner la barre de menus, avant les autres panneaux, et émettre `SetLanguage`. Vérifier, avec egui_kittest :
  - le scénario « Choix de l'anglais » d'`ui-language` ;
  - le sous-menu grisé avec une seule langue, et aucune barre de menus sans application ;
  - les tests existants de l'interface passent. Les positions sont lues dans les rectangles des nœuds d'accessibilité, jamais écrites en dur.
- [x] 5.2 Mettre à jour le titre de la fenêtre native (design.md, D9). Vérifier : le scénario « Changement de langue » de l'exigence « Titre de la fenêtre native mis à jour » d'`app-launch`, par les commandes de fenêtre de la sortie d'egui, ou, à défaut, par un test de la petite structure qui compare les titres.
- [x] 5.3 Renouveler les captures `main_window` et `form`, et ajouter `main_window_en` (`UPDATE_SNAPSHOTS=1 cargo test -p ortelia-ui-egui`). Regarder chaque image avant de la versionner. Vérifier :
  - les scénarios « Fenêtre principale conforme » et « Annuaire en anglais conforme » du delta d'`ui-snapshots` passent en local avec lavapipe ;
  - la capture `open_error` n'a pas changé.

## 6. Essai manuel et documents

- [x] 6.1 Essai manuel par `/lancer`, ou sous Windows par une compilation native si WSLg n'ouvre pas la fenêtre. Regarder :
  - le menu `Affichage > Langue`, et le passage à l'anglais puis au français, avec une personne sélectionnée et un filtre actif ;
  - le titre de la fenêtre native, qui suit la langue ;
  - après la fermeture, la clé `language` de `app.session.json`, puis la réouverture dans la langue choisie ;
  - sans `app.session.json`, la langue du système : celle de Windows, ou `LANG=en_US.UTF-8 tools/launch.sh` dans WSL2.

  Vérifier : ces constats, un journal sans `ERROR` ni avertissement d'Ortelia, qui cite les langues du système et la langue courante, et `git status` sans `app.session.json`.
- [x] 6.2 Mettre à jour les documents :
  - `CLAUDE.md` :
    - état du projet : changement `choix-langue` ;
    - `app.json` au format 0.8, et description de `examples/annuaire` ;
    - les catalogues `locales/*.ftl` de `ortelia-presentation`, à compléter dans les deux langues, et le test qui le vérifie ;
    - les langues du système lues par l'exécutable seulement ;
    - conventions egui : barre de menus, titre de la fenêtre par `ViewportCommand::Title` ;
  - `docs/feuille-de-route-annuaire.md` : changement 1 de l'incrément 4 fait, avec ce qu'il apporte, et le changement `messages-traduits` à venir ;
  - `docs/architecture-couches.md` : la langue courante unique, les textes d'Ortelia par Fluent, rendus par la présentation, et le journal en anglais, avec la décision qui les établit.

  Vérifier : aucun renvoi à `docs/cadrage-prive/` dans les fichiers versionnés modifiés, et les commandes citées s'exécutent telles qu'écrites.

## 7. Revue et vérification

- [x] 7.1 `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy pour Linux et pour la cible Windows, tests, règle des couches, schémas, test de fumée). Vérifier : le bilan de `/verifier` est entièrement vert, et `openspec validate choix-langue --strict` réussit.

## Workflow follow-up

- Après la fusion de la pull request, archiver le changement (`/openspec-archive-change`) sur une branche dédiée. Vérifier ensuite que `openspec/specs/` contient `ui-language` et `ui-texts`, et que les deltas y sont fusionnés.
- Explorer puis proposer le second changement de l'incrément 4, `messages-traduits`.
