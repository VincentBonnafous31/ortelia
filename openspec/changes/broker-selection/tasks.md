# Tâches : broker-selection

Chaque tâche laisse le workspace compilable et les tests au vert. Les commandes se lancent dans WSL2, avec `CARGO_TARGET_DIR=~/target/ortelia`.

## 1. Format 0.7 de `app.json` (`ortelia-config`)

- [x] 1.1 Ajouter les définitions du format 0.7 (design.md, D1) :
  - `ChannelDef` et `AppFile::channels` ;
  - dans les widgets : `TableWidget::data` (obligatoire), `send` et `receive`, `FormWidget::receive`, et `FormWidget::class` facultative ;
  - les accesseurs `Widget::send` et `Widget::receive` ;
  - la disparition de `ViewDef::data`, et avec lui des erreurs `MissingData` et `UnexpectedData` ;
  - `CheckedView::Form { id, class: Option<ClassId> }` ;
  - `APP_FORMAT_VERSION` à `0.7`, avec les textes `app.json` des tests, où `data` passe dans le widget ;
  - `examples/annuaire/app.json` au format 0.7 : `data` et `"send": "personne"` dans le widget de la table `personnes`, `"receive": ["personne"]` dans celui de la vue `proprietes`, et le canal `personne`.

  En attendant la tâche 2.4, `LayoutNode::build` traite une vue formulaire sans classe comme une vue vide, et la présentation ignore les canaux.

  Vérifier :
  - un test par scénario des exigences suivantes du delta d'`app-config` : « Contenu de `app.json` », « Version du format », « Contenu de la fenêtre », « Données d'une vue vérifiées contre le modèle », « Données selon le widget », « Envoi et réception selon le widget » et « Classe d'une vue formulaire vérifiée » ;
  - pour une clé refusée dans un widget, la ligne citée par l'erreur est dans l'objet de ce widget (design.md, Risks) ;
  - tous les tests existants passent, captures comprises.
- [x] 1.2 Vérifier les canaux et construire la table de routage `CheckedApp::channels`, où les widgets sont désignés par leur vue (design.md, D2) :
  - erreurs : `DuplicateChannel`, `UnknownChannel` et `DuplicateReceive` ;
  - avertissements : `ChannelWithoutSender` et `UnusedChannel`, transmis par `CheckedApp::warnings`.

  Vérifier :
  - un test par scénario des exigences « Canaux déclarés », « Canaux d'un widget » et « Canaux inutilisés signalés » du delta d'`app-config` ;
  - l'annuaire s'ouvre sans avertissement.
- [x] 1.3 Régénérer les schémas (`cargo xtask gen-schemas`) et adapter leurs tests (`xtask/src/schemas.rs`). Vérifier :
  - un test par scénario de l'exigence « Schémas générés depuis le code » du delta de `config-schemas`, dont « Clés du schéma de `app.json` » et « Clés d'une vue et de ses widgets » ;
  - `cargo xtask gen-schemas --check` se termine avec le code 0, et `examples/annuaire/app.json` est valide pour `schemas/app.schema.json`.

## 2. Sélection et broker dans la présentation (`ortelia-presentation`)

- [x] 2.1 Ajouter la sélection de la table (design.md, D4) :
  - `selected`, `anchor`, `cursor` et `cursor_moves` ;
  - les intentions `ClickRow { row, toggle, range }`, `SelectNext` et `SelectPrevious`, et leurs règles ;
  - `TableRef::is_selected`, `cursor_moves` et `cursor_row` ;
  - dans le nouveau module `broker`, les types `Event` et `EventKind` ;
  - `TableView::apply` rend `Option<Event>`, avec les objets dans l'ordre de la liste du document. `AppState::dispatch` ne l'utilise pas encore.

  Vérifier : un test par scénario des exigences suivantes de `table-view`, au niveau de la présentation :
  - « Sélection par clic », « Sélection par Ctrl+clic », « Sélection d'une plage par Maj+clic » et « Sélection au clavier » ;
  - « Sélection gardée par objet », et « Objet sélectionné caché par le filtre » pour la sélection et le surlignage ;
  - « Surlignage des lignes sélectionnées » ;
  - « Envoi de la sélection » : « Plage dans l'ordre du document » et « Clic sur la ligne déjà sélectionnée ».
- [x] 2.2 Retirer de la sélection les objets qui ne sont plus dans la liste (design.md, D4) :
  - `prepare` garde l'objet parent de la liste, et filtre `selected`, `anchor` et `cursor` quand la révision change ;
  - `prepare` rend `Option<Event>` ;
  - `AppState::prepare` prépare toutes les tables avant toute livraison.

  Vérifier : un test par scénario de l'exigence « Objet retiré de la sélection » de `table-view`, et un pour « Retrait envoyé ». Ces tests travaillent sur une copie de l'annuaire dans un dossier temporaire, par une transaction du Document.
- [x] 2.3 Écrire le routage (design.md, D3) :
  - `Broker`, construit depuis `CheckedApp::channels`, dans `OpenedApp` ;
  - `publish`, appelé par `dispatch` et `prepare` ;
  - `ViewNode::receive`, qui passe l'événement au widget de la vue : à la table (objets de sa liste, sans défilement) ou au formulaire (un seul objet, sinon aucun) ;
  - les compteurs de réception, en `#[cfg(test)]` ;
  - la ligne de journal `DEBUG`, sans valeur de donnée ;
  - la suppression de `AppState::set_form_object`. Les tests de la présentation et le `show` des tests de l'interface passent par le broker, ou par l'intention de clic sur une ligne.

  Vérifier :
  - un test par scénario des exigences d'`event-broker`, au niveau de la présentation, sauf « Maître-détail de l'annuaire » : « Événement générique », « Livraison par canal », « Réception de plusieurs canaux », « Pas de renvoi », « Livraison immédiate » et « Widget sans canal » ;
  - un test par scénario des exigences « Réception d'une sélection » (« Table synchronisée », « Objet hors de la liste ») et « Objet sélectionné caché par le filtre » (le formulaire montre toujours `Martin`) de `table-view` ;
  - un test par scénario de l'exigence « Objet montré » de `form-view` ;
  - tous les tests de l'interface passent.
- [x] 2.4 Construire la vue formulaire sans classe (design.md, D5) :
  - un formulaire par classe concrète, construit à l'ouverture ;
  - `FormRef::form()` rend `Option<&FormGrid>` ;
  - fin du traitement provisoire de la tâche 1.1 ;
  - `form::draw_form_view` (`ortelia-ui-egui`) ne dessine rien sans formulaire.

  Vérifier :
  - un test par scénario des exigences « Vue formulaire », « Formulaire selon la classe de l'objet » et « Libellés des formulaires de toute classe » du delta de `form-view` ;
  - un test egui_kittest montre qu'une vue sans classe ni objet n'affiche aucun libellé.
- [x] 2.5 Vérifier que la sélection reste hors de l'état de session. Vérifier : un test du scénario « Sélection à la fermeture » du delta de `session-state`, sur une copie de l'annuaire dans un dossier temporaire.

## 3. Dessin et clavier (`ortelia-ui-egui`, module `table`)

- [x] 3.1 Relire dans les sources d'egui et d'egui_extras 0.37.0 les points de l'API cités par design.md (contexte et D6), et corriger design.md en cas d'écart. Puis :
  - lignes cliquables et surlignées ;
  - labels des cellules non sélectionnables ;
  - intentions `ClickRow`, avec Ctrl (`modifiers.command`) et Maj.

  Vérifier, avec egui_kittest :
  - le scénario « Clic, Ctrl+clic et Maj+clic sur des lignes » de `table-view` ;
  - les deux scénarios de l'exigence « Maître-détail de l'annuaire » d'`event-broker`, de bout en bout, l'application dispatchant ses intentions ;
  - les tests existants de la table, du filtre et du formulaire passent.
- [x] 3.2 Ajouter le focus et les flèches (design.md, D6) :
  - zone focalisable enregistrée à chaque image ;
  - focus donné au clic sur une ligne, et filtre de focus pour les flèches ;
  - intentions `SelectNext` et `SelectPrevious` ;
  - défilement par `scroll_to_row` quand `cursor_moves` change.

  Vérifier, avec egui_kittest, un test par scénario des exigences de `table-view` :
  - « Focus de la table » et « Défilement jusqu'à la ligne courante » ;
  - « Flèches dans le filtre » ;
  - « Pas de défilement » de « Réception d'une sélection ».

  Les positions sont lues dans les rectangles des nœuds d'accessibilité, jamais écrites en dur.
- [x] 3.3 Renouveler la capture `form` : parts 0,4 et 0,6, puis `Dupont` sélectionné par l'intention de clic sur sa ligne (`UPDATE_SNAPSHOTS=1 cargo test -p ortelia-ui-egui`). Regarder l'image avant de la versionner. Vérifier :
  - le scénario « Formulaire conforme » du delta d'`ui-snapshots` passe en local avec lavapipe ;
  - les captures `main_window` et `open_error` n'ont pas changé.

## 4. Essai manuel et documents

- [x] 4.1 Essai manuel par `/lancer`, en regardant :
  - le clic sur une personne, qui la montre dans le formulaire ;
  - Ctrl+clic et Maj+clic, qui vident le formulaire dès que deux personnes sont sélectionnées ;
  - les flèches après un clic, et le défilement sur l'annuaire de 50 000 personnes (`cargo xtask gen-data --model annuaire --count 50000 --out ~/annuaire-50k`, puis `tools/launch.sh --release -- ~/annuaire-50k`) ;
  - un filtre qui cache la personne montrée : elle reste dans le formulaire, et sa ligne est de nouveau surlignée quand on efface le filtre.

  Vérifier : ces constats, un journal sans `ERROR` ni avertissement, et `git status` sans `app.session.json`. Si WSLg ne s'ouvre pas, faire l'essai sous Xvfb et le dire dans le bilan.

  Fait le 2026-11-28 sous Windows (compilation native), WSLg n'ouvrant pas la fenêtre : constats confirmés, sur l'annuaire et sur 50 000 personnes en release ; journal sans `WARN` ni `ERROR` d'Ortelia ; `app.session.json` ignoré par git.

- [x] 4.2 Mettre à jour les documents :
  - `CLAUDE.md` :
    - état du projet : changement `broker-selection`, incrément 3 terminé ;
    - `app.json` au format 0.7, et description de `examples/annuaire` ;
    - conventions egui : lignes cliquables, labels des cellules non sélectionnables, focus d'une table, filtre de focus des flèches, `scroll_to_row` ;
  - `docs/feuille-de-route-annuaire.md` :
    - changement 3 de l'incrément 3 fait, avec ce qu'il apporte ;
    - notés pour plus tard dans la table : un réglage du défilement jusqu'à une sélection reçue, et l'affichage ou le masquage des colonnes ;
  - `docs/architecture-couches.md` :
    - le broker (événement générique, canaux déclarés, livraison sans observateurs, pas de renvoi) et la décision qui l'établit ;
    - la vue, conteneur de son widget, qui porte ses données et ses canaux ;
    - les formulaires déclarés par classe et partagés par les vues.

  Vérifier : aucun renvoi à `docs/cadrage-prive/` dans les fichiers versionnés modifiés, et les commandes citées s'exécutent telles qu'écrites.

## 5. Revue et vérification

- [x] 5.1 `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy pour Linux et pour la cible Windows, tests, règle des couches, schémas, test de fumée). Vérifier : le bilan de `/verifier` est entièrement vert, et `openspec validate broker-selection --strict` réussit.
Fait le 2026-11-28 : `/verifier` vert sauf le test de fumée, qui ne s'ouvre pas sous WSLg (panne de l'environnement, voir 4.1) ; passé sous Xvfb (`xvfb-run -a cargo test -p ortelia --test smoke -- --ignored`), comme dans la CI. `openspec validate broker-selection --strict` réussit.

## Workflow follow-up

- Après la fusion de la pull request, archiver le changement (`/openspec-archive-change`) sur une branche dédiée. Vérifier ensuite que `openspec/specs/` contient `event-broker`, et que les deltas y sont fusionnés.
