# Tâches : actions

Chaque tâche laisse le workspace compilable et les tests au vert. Les commandes se lancent dans WSL2, avec `CARGO_TARGET_DIR=~/target/ortelia`.

## 1. Format 0.11 de `app.json` (`ortelia-config`)

- [x] 1.1 Ajouter les définitions du format 0.11 (design.md, D1, D2) :
  - `ActionDef` (`Create`, `Delete`) et ses accesseurs communs, `AppFile::actions` ;
  - `TableWidget::toolbar` et `context_menu`, `TreeWidget::context_menu` (`contextMenu`) ;
  - `Shortcut` et `ShortcutKey`, avec la lecture d'un texte de raccourci ;
  - `CheckedAction`, `CheckedApp::actions` et les indices `toolbar` et `context_menu` des vues vérifiées, résolus sans les vérifications de la tâche 1.2 (un nom introuvable est encore une erreur interne) ;
  - `APP_FORMAT_VERSION` à `0.11`, avec tous les textes `app.json` des tests du workspace ;
  - `examples/annuaire/app.json` au format 0.11 (design.md, D10) : les deux actions, leurs libellés dans les deux langues, `toolbar` et `contextMenu` de la table, `contextMenu` de l'arbre.

  Vérifier :
  - un test par scénario des exigences « Version du format », « Contenu de `app.json` », « Actions déclarées » (sauf « Identifiant en double ») et « Clés d'une action » du delta d'`app-config` ;
  - les scénarios « Bandeau d'un arbre » et « Menu d'un formulaire » d'« Actions d'un widget » ;
  - tous les tests existants passent, captures comprises.
- [x] 1.2 Vérifier les actions contre le modèle et contre les widgets (design.md, D2) :
  - les nouvelles erreurs de `ConfigError`, chacune avec son bras dans `user_message()`, son exemple dans `message::samples()` et son message dans `locales/fr/config.ftl` et `locales/en/config.ftl` ;
  - la fonction des enfants montrés par un arbre pour une classe, partagée avec l'arbre de la présentation ;
  - les libellés des actions acceptés comme clés libres (« Clé qui ne désigne rien »).

  Vérifier :
  - un test par scénario des exigences « Actions déclarées » (« Identifiant en double »), « Création vérifiée contre le modèle », « Suppression vérifiée contre le modèle », « Actions d'un widget », « Actions d'une table vérifiées », « Actions d'un arbre vérifiées », « Raccourcis vérifiés » et « Raccourci unique dans un widget » du delta d'`app-config` ;
  - les scénarios « Clé libre d'une action » et « Clé du libellé d'une action » du delta de `labels` ;
  - les tests de couverture des catalogues (`texts`) passent avec les nouveaux messages ;
  - l'annuaire s'ouvre sans erreur ni avertissement.
- [x] 1.3 Régénérer les schémas (`cargo xtask gen-schemas`) et adapter leurs tests (`xtask/src/schemas.rs`). Vérifier :
  - un test par scénario de l'exigence « Schémas générés depuis le code » du delta de `config-schemas`, dont « Actions polymorphes » et « Clés d'une vue et de ses widgets » ;
  - `cargo xtask gen-schemas --check` se termine avec le code 0.

## 2. Source vidée (`ortelia-service`)

- [x] 2.1 Traiter la suppression de l'objet qui tient la branche d'une source (design.md, D9) : l'état « objet vivant au dernier enregistrement » par source, la source modifiée quand cet objet meurt, l'écriture d'une branche vide, l'état mis à jour après l'écriture. Vérifier : un test par scénario de l'exigence « Source dont l'objet qui tient la branche est supprimé » du delta de `data-saving`, sur une copie de l'annuaire dans un dossier temporaire, par des transactions du Document ; les tests existants de l'enregistrement passent.

## 3. Actions dans la présentation (`ortelia-presentation`)

- [x] 3.1 Écrire le module `actions` (design.md, D3, D6) :
  - les actions résolues, avec le texte de leur libellé et de leur raccourci dans la langue courante, recalculés au changement de langue ;
  - `target()` pour une table et pour un arbre, la place d'un `Create`, la référence pleine ;
  - `ActionItem`, `AppState::toolbar(view)` et `AppState::shortcuts(view)` ;
  - les libellés manquants des actions proposées, signalés au lancement ;
  - les messages Fluent des noms des modificateurs et des touches, dans les deux catalogues `ui.ftl`, dans `Message` et `Message::samples` ;
  - dans `docs/architecture-couches.md`, un § 16 « Actions » : actions déclarées et citées par les widgets, applicabilité déduite avec la cible, exécution par `AppState`, source vidée par la suppression de l'objet qui la tient (décisions D45 et D46).

  Vérifier :
  - un test par scénario des exigences « Création applicable dans une table », « Création applicable dans un arbre », « Référence pleine » et « Suppression applicable » de `actions` ;
  - le scénario « Bandeau de l'annuaire » et « Bouton actif après une sélection » de « Bandeau de la table », au niveau de la présentation (`toolbar`) ;
  - un test par scénario de l'exigence « Noms des touches d'un raccourci » du delta de `ui-texts` ;
  - le scénario « Libellé d'une action manquant » du delta de `labels`.
- [x] 3.2 Exécuter une création (design.md, D5) : `Intent::Action`, ignorée sans cible ou pendant une boîte ; la transaction ; la table qui efface son filtre, sélectionne l'objet seul et en fait la ligne courante à faire défiler ; l'arbre qui déplie le parent et fait de même ; la sélection publiée. Vérifier :
  - un test par scénario des exigences « Objet créé », « Objet créé depuis une table », « Objet créé depuis un arbre » et « Aucune action pendant une boîte » de `actions`, et du scénario « Astérisque après une création » ;
  - un test par scénario de l'exigence « Création avec une copie modifiée » du delta de `form-editing`.
- [x] 3.3 Exécuter une suppression (design.md, D5, D6) :
  - la boîte `ConfirmDelete`, ses textes Fluent (titre, boutons, quatre textes paramétrés), et `Intent::ConfirmDelete` ;
  - l'objet qui prend la place, calculé par la table et par l'arbre avant la transaction ;
  - la transaction `delete_many`, puis la sélection publiée.

  Vérifier :
  - un test par scénario des exigences « Confirmation d'une suppression » (sauf « Échap »), « Sélection après une suppression dans une table » et « Sélection après une suppression dans un arbre » de `actions` ;
  - un test par scénario de l'exigence « Objet montré supprimé » du delta de `form-editing` ;
  - un test par scénario des exigences « Titre et boutons de la confirmation d'une suppression », « Texte de la confirmation pour un objet » et « Texte de la confirmation pour plusieurs objets » du delta de `ui-texts` ;
  - le scénario « Suppression enregistrée » d'« Ajouter et supprimer dans l'annuaire », par l'intention Enregistrer sur une copie de l'annuaire.
- [x] 3.4 Ajouter le clic droit et le menu contextuel (design.md, D4) : `TableIntent::ContextClick` et `TreeIntent::ContextClick`, qui sélectionnent la ligne non sélectionnée et publient la sélection ; `AppState::context_menu(view, row)`, calculé pour la sélection que le clic droit va produire, sans rien modifier. Vérifier : un test par scénario des exigences « Menu contextuel », « Clic droit sur une ligne » et « Raccourci montré » de `actions`, au niveau de la présentation (entrées et textes des raccourcis).

## 4. Dessin des actions et annuaire (`ortelia-ui-egui`)

- [x] 4.1 Dessiner le bandeau de la table, sur la ligne du filtre (design.md, D8) : un bouton par action, grisé quand elle ne s'applique pas, raccourci en infobulle, `Intent::Action` au clic. Vérifier : un test egui_kittest par scénario de « Bandeau de la table » de `actions`, et le scénario « Bouton du bandeau » d'« Interactions des actions traduites en intentions ».
- [x] 4.2 Dessiner le menu contextuel de la table et de l'arbre (design.md, D4, D8) :
  - clic droit sur une ligne, qui émet `ContextClick` ;
  - zone sous les lignes ;
  - menu attaché seulement s'il n'est pas vide, entrées avec leur raccourci, `Intent::Action` au choix.

  Vérifier :
  - un test egui_kittest par scénario de « Menu contextuel » et de « Clic droit sur une ligne » de `actions` ;
  - le scénario « Clic droit dans l'arbre » d'« Interactions des actions traduites en intentions » ;
  - le scénario « Menu de la table en français » de « Raccourci montré », dans l'interface.
- [x] 4.3 Lire les raccourcis (design.md, D7) : quand la table ou l'arbre a le focus, les raccourcis de la vue, du plus précis au moins précis, avant Ctrl+S. Vérifier : un test egui_kittest par scénario de « Raccourci d'une action » de `actions`.
- [x] 4.4 Dessiner la boîte de confirmation : titre, texte, boutons Supprimer et Annuler, Échap qui ferme. Vérifier : le scénario « Échap » de « Confirmation d'une suppression », et un test egui_kittest qui choisit Supprimer puis vérifie que `Dupont` a disparu de la table et de l'arbre.
- [x] 4.5 Terminer l'annuaire dans l'interface :
  - les captures qui montrent la table renouvelées par `UPDATE_SNAPSHOTS=1`, et regardées avant d'être versionnées ;
  - les nouvelles captures `delete_confirmation` et `tree_context_menu` ;
  - dans `CLAUDE.md`, les conventions egui du menu contextuel (calculé pour la sélection future, attaché seulement s'il n'est pas vide) et des raccourcis (`consume_shortcut` ignore Maj et Alt en trop, ordre de lecture).

  Vérifier :
  - le scénario « Ajout renseigné puis enregistré » d'« Ajouter et supprimer dans l'annuaire », par egui_kittest, sur une copie de l'annuaire dans un dossier temporaire ;
  - les captures concordent avec leurs références (`ui-snapshots`, exigences modifiée et ajoutées) ;
  - l'application générée par `cargo xtask gen-data --model annuaire --count 1000` s'ouvre sans erreur ni avertissement.

## 5. Fin de l'incrément

- [x] 5.1 Mettre à jour les documents de fin d'incrément :
  - dans `CLAUDE.md`, l'état du projet (incrément 8 terminé, changement `actions`) et la description de `examples/annuaire/` (format 0.11, actions) ;
  - dans `docs/feuille-de-route-annuaire.md`, l'incrément 8 marqué fait, avec les décisions prises au début de l'incrément et le résultat.

  Vérifier que les deux documents citent le format 0.11 et les actions `ajouter-personne` et `supprimer-personne`.
- [x] 5.2 Essai manuel, par l'utilisateur (`/lancer`, ou version Windows compilée en local), sur une copie de l'annuaire :
  - ajouter une personne depuis le bandeau, le menu contextuel de la table et celui de l'annuaire dans l'arbre, et par Ctrl+N ;
  - la renseigner dans le formulaire ;
  - supprimer une puis plusieurs personnes, par le menu et par Suppr ;
  - enregistrer, puis rouvrir.
- [x] 5.3 Lancer `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy pour Linux et Windows, tests, règle des couches, schémas, test de fumée), et corriger ce qu'ils trouvent. Vérifier : `tools/check.sh` se termine sans erreur.

## Workflow follow-up

- Commit et pull request sur demande de l'utilisateur, puis archivage du changement (`/openspec-archive-change`) sur la même branche, avant la fusion de la pull request.
