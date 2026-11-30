# Tâches : arbre

Chaque tâche laisse le workspace compilable et les tests au vert. Les commandes se lancent dans WSL2, avec `CARGO_TARGET_DIR=~/target/ortelia`.

## 1. Format 0.9 de `app.json` (`ortelia-config`)

- [x] 1.1 Ajouter les définitions du format 0.9 (design.md, D1) :
  - `LabelDef`, `TreeDef`, `TreeChildDef`, et `PresentationDef::label` et `tree` ;
  - la variante `Widget::Tree(TreeWidget)` (`data`, `expandLevels`, `send`, `receive`), couverte par `Widget::send` et `Widget::receive` ;
  - `CheckedPresentation::label` et `tree`, `CheckedView::Tree(CheckedTreeView)`, résolus sans les vérifications de la tâche 1.2 (un nom introuvable est encore une erreur interne) ;
  - `APP_FORMAT_VERSION` à `0.9`, avec les textes `app.json` des tests ;
  - `examples/annuaire/app.json` au format 0.9 : libellés `Racine` et `Annuaire` dans les deux langues, présentations de `Racine` et `Annuaire` avec leurs enfants, libellé `nom` de `Personne`. La fenêtre ne change pas encore (tâche 4.3) ;
  - `examples/annuaire/annuaire.model.json` revient à son état d'avant, sans `Annuaire.nom`.

  En attendant les tâches 3.2 et 4.2, `LayoutNode::build` traite une vue arbre comme une vue vide.

  Vérifier :
  - un test par scénario des exigences suivantes du delta d'`app-config` : « Version du format », « Contenu de la fenêtre », « Présentations vérifiées contre le modèle », « Données selon le widget » et « Envoi et réception selon le widget » ;
  - « Libellé sans attribut » de « Libellé d'une présentation vérifié » ;
  - tous les tests existants passent, captures comprises.
- [x] 1.2 Vérifier le libellé, les enfants, les données et les niveaux d'un arbre contre le modèle :
  - les nouvelles erreurs de `ConfigError` (design.md, D1), chacune avec son bras dans `user_message()`, son exemple dans `message::samples()` et son message dans `locales/fr/config.ftl` et `locales/en/config.ftl` ;
  - les vues arbre vérifiées à toute profondeur dans les splits.

  Vérifier :
  - un test par scénario des exigences « Libellé d'une présentation vérifié », « Enfants d'un arbre vérifiés », « Données d'un arbre vérifiées contre le modèle » et « Niveaux dépliés d'un arbre vérifiés » du delta d'`app-config` ;
  - les tests de couverture des catalogues (`texts`) passent avec les nouveaux messages ;
  - l'annuaire s'ouvre sans erreur ni avertissement.
- [x] 1.3 Régénérer les schémas (`cargo xtask gen-schemas`) et adapter leurs tests (`xtask/src/schemas.rs`). Vérifier :
  - un test par scénario de l'exigence « Schémas générés depuis le code » du delta de `config-schemas`, dont « Clés d'une vue et de ses widgets » et « Libellé et arbre d'une présentation » ;
  - `cargo xtask gen-schemas --check` se termine avec le code 0.

## 2. Sélection partagée (`ortelia-presentation`)

- [x] 2.1 Extraire la sélection de la table dans le module `selection` (design.md, D4) : `RowSelection` (`selected`, `anchor`, `cursor`, `cursor_moves`, `click`, `step`, `replace`, `retain_alive`) et le trait `VisibleRows`, que `TableView` implémente sur ses index. L'événement reste construit par la table, dans l'ordre de sa liste.

  Vérifier : les tests de sélection de la table (`table/selection_tests.rs`), du broker et de l'interface passent sans être modifiés, hors chemins d'import ; le comportement de la table ne change pas.

## 3. Libellés d'objets et arbre dans la présentation (`ortelia-presentation`)

- [x] 3.1 Écrire le module `object_label` (design.md, D2) : `ObjectLabels`, ses règles par classe (`LabelRule`), construites par `LabelLookup` pour un ensemble de classes, `text(store, obj)`, et la reconstruction dans une autre langue.

  Vérifier : un test par scénario de la spécification `object-labels`, sur l'annuaire et sur des modèles écrits par les tests (`Employe` sous-classe de `Personne`).
- [x] 3.2 Écrire la structure de l'arbre dans le module `tree` (design.md, D3, D6) :
  - `TreeView` : enfants par classe, lignes visibles par un parcours à pile explicite, recalculées sur la révision et le compteur de dépliages, niveaux dépliés à la première préparation, nœuds dépliés gardés par objet et purgés des objets morts ;
  - `TreeRef` (`row_count`, et pour une ligne `depth`, `expandable`, `expanded`, `label`) et l'intention `TreeIntent::Toggle` ;
  - `ViewContent::Tree`, `ViewRef::Tree`, `Intent::Tree { view, intent }`, et les bras de `LayoutNode::build`, `relabel`, `ViewNode::prepare`, `ViewNode::receive` et de la construction de l'état de session (`None`) ;
  - côté `ortelia-ui-egui`, le bras de `ViewRef::Tree`, qui ne dessine rien en attendant la tâche 4.2 ;
  - dans `docs/architecture-couches.md`, un § 14 « Arbre et libellé d'un objet » : la règle du libellé par classe, les lignes visibles recalculées à la révision, l'arbre dessiné comme une table d'une colonne pour le TreeTable (décisions D41 et D42).

  Vérifier : un test par scénario des exigences « Arbre d'une vue », « Enfants déclarés par la présentation », « Enfants déduits du modèle », « Nœud dépliable », « Déplier et replier un nœud », « Nœuds dépliés gardés par objet », « Niveaux dépliés à l'ouverture » et « Lignes de l'arbre recalculées à chaque révision » de `tree-view`. Les tests ouvrent une copie de l'annuaire dont `app.json` a une vue arbre, dans un dossier temporaire, et passent par une transaction du Document pour les modifications.
- [x] 3.3 Ajouter la sélection de l'arbre (design.md, D3, D4) :
  - `TreeIntent::ClickRow`, `SelectNext`, `SelectPrevious`, `CollapseOrParent` et `ExpandOrFirstChild`, par `RowSelection` ;
  - la ligne courante ramenée au nœud replié qui la cache ;
  - `TreeRef::is_selected`, `cursor_moves` et `cursor_row` ;
  - l'événement dans l'ordre de l'arbre, envoyé par `dispatch` et, après un retrait, par `prepare` ;
  - la réception des objets que l'arbre peut montrer, sans dépliage ni défilement.

  Vérifier : un test par scénario des exigences « Sélection à la souris », « Sélection par les flèches haut et bas », « Flèches droite et gauche », « Sélection cachée par un nœud replié », « Objet retiré de la sélection de l'arbre », « Envoi de la sélection de l'arbre », « Réception d'une sélection par l'arbre » et « Surlignage des lignes sélectionnées de l'arbre » de `tree-view`, au niveau de la présentation.
- [x] 3.4 Signaler les libellés manquants des arbres, et ajouter les textes des triangles :
  - les clés manquantes rassemblées par `ObjectLabels` pour les classes qu'un arbre peut montrer (design.md, D2), au lancement et à chaque changement de langue ;
  - `Message::TreeExpand` et `Message::TreeCollapse` (`tree-expand`, `tree-collapse`) dans les deux catalogues `ui.ftl`, dans `Message::samples` et dans `UiTexts`.

  Vérifier : un test par scénario de l'exigence « Libellés manquants d'un arbre » du delta de `labels` ; les tests de `texts` passent avec les nouveaux messages.

## 4. Dessin de l'arbre et annuaire (`ortelia-ui-egui`, exemples)

- [x] 4.1 Sortir de `table.rs` ce que la table et l'arbre ont en commun, dans un module `rows` (design.md, D5) : zone de focus enregistrée à chaque image, demande de focus au clic, filtre des flèches (verticales seules, ou les quatre), lecture des flèches, ligne à faire défiler quand `cursor_moves` change.

  Vérifier : les tests de la table dans `ortelia-ui-egui` passent sans être modifiés, captures comprises.
- [x] 4.2 Écrire le module `tree` (design.md, D5) :
  - table d'une colonne, retrait par profondeur, triangle `⏷` / `⏵` nommé `Replier` / `Déplier` dans la langue courante, libellé non sélectionnable ;
  - nœud de rôle `Tree` ;
  - intentions : clic avec Ctrl et Maj, triangle, double-clic, quatre flèches quand l'arbre a le focus ;
  - défilement jusqu'à la ligne courante ;
  - dans `CLAUDE.md`, les conventions egui de l'arbre (table d'une colonne, triangle qui garde son clic, flèches horizontales retenues, recherche des lignes sous le rôle `Tree`).

  Vérifier : un test egui_kittest par scénario des exigences « Affichage du view-model de l'arbre », « Interactions de l'arbre traduites en intentions », « Focus de l'arbre » et « Défilement de l'arbre jusqu'à la ligne courante » de `tree-view`, et de l'exigence « Noms des triangles de l'arbre » du delta de `ui-texts`. Les tests ouvrent une copie de l'annuaire avec une vue arbre.
- [x] 4.3 Montrer l'arbre dans l'annuaire (design.md, D7) :
  - `examples/annuaire/app.json` : split `general` de poids `[20, 80]`, vue `arbre` (`data` `/`, `expandLevels` 2, envoie et reçoit `personne`), puis le split `principal` inchangé, dont la table reçoit aussi `personne` ;
  - les tests de disposition et d'état de session recalculés selon les deltas de `window-layout` et de `session-state` (largeurs, séparation glissée de 80 points) ;
  - les tests qui trouvaient `Dupont` une seule fois, limités à leur vue ;
  - les captures `main_window`, `form` et `main_window_en` renouvelées par `UPDATE_SNAPSHOTS=1`, et regardées avant d'être versionnées.

  Vérifier :
  - un test par scénario de « Contenu de `app.json` » (`app-config`), des exigences modifiées de `window-layout` et de `session-state`, et de « Arbre non enregistré » (`session-state`) ;
  - un test egui_kittest par scénario de « Maître-détail de l'annuaire par l'arbre » (`tree-view`), et des scénarios « Personne choisie dans la table » et « Personne cachée sous l'annuaire replié » de « Réception d'une sélection par l'arbre » dans l'interface ;
  - les captures concordent avec leurs nouvelles références (`ui-snapshots`) ;
  - l'application générée par `cargo xtask gen-data --model annuaire --count 1000` s'ouvre sans erreur ni avertissement.
- [x] 4.4 Ajouter à `table-bench` la mesure du dépliage de l'annuaire dans l'arbre (design.md, D8). Vérifier :
  - le test de l'exemple passe sur `examples/annuaire` ;
  - sur 100 000 personnes générées, en release, le dépliage prend moins de 200 ms (`tree-view`, « Performances du dépliage ») ; le temps mesuré est noté dans `CLAUDE.md`, à côté de celui de l'écriture.

## 5. Fin de l'incrément

- [x] 5.1 Mettre à jour les documents de fin d'incrément : dans `CLAUDE.md`, l'état du projet (incrément 6 terminé, changement `arbre`) et la description de `examples/annuaire/` (format 0.9, arbre) ; dans `docs/feuille-de-route-annuaire.md`, l'incrément 6 marqué fait, avec le résultat. Vérifier que les deux documents citent le format 0.9 et le split `general`.
- [x] 5.2 Essai manuel, par l'utilisateur (`/lancer`, ou version Windows compilée en local) : l'arbre de l'annuaire, déplier et replier à la souris et au clavier, un clic sur une personne la montre dans le formulaire et la sélectionne dans la table ; puis un annuaire de 50 000 personnes (`cargo xtask gen-data --model annuaire --count 50000`) se déplie et défile de façon fluide.
- [x] 5.3 Lancer `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy pour Linux et Windows, tests, règle des couches, schémas, test de fumée), et corriger ce qu'ils trouvent. Vérifier : `tools/check.sh` se termine sans erreur.

## Workflow follow-up

- Commit et pull request sur demande de l'utilisateur, puis archivage du changement (`/openspec-archive-change`) sur la même branche.
