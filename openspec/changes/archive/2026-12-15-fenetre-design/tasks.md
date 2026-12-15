# Tâches : fenêtre de design

Les commandes `cargo` se lancent dans WSL2 avec `CARGO_TARGET_DIR=~/target/ortelia`.

## 1. Ressources incluses

- [x] 1.1 Déplacer le métamodèle dans `crates/ortelia-model/builtin/metamodel.model.json` (`git mv`), et l'application de design dans `crates/ortelia-service/builtin/design/` (`app.json`, `editor.model.json`, `base-types.json`, `icons/`) ; mettre à jour les inclusions et les tests qui les citent (`tests/metamodel_schema.rs`, format par défaut, ordre des types de base) (D198).
- [x] 1.2 Dans `ortelia-service`, la table des fichiers inclus (module `builtin`) et la lecture unique (`builtin::read`, `read_to_string`, `open`) des noms `ortelia:design/…` et du disque, avec la résolution d'un nom relatif depuis `ortelia:design/`, pour `app.json`, les modèles, les sources et les icônes ; l'emplacement d'une application devient un nom (`Location`) ; tests : application de design ouverte, icônes incluses, fichier inclus introuvable (D197).
- [x] 1.3 `app.json` de l'application de design : source `modele` sans fichier, menu « Fichier » réduit (Recharger le modèle, Enregistrer, Quitter), action `ToggleDesign` dans « Affichage » ; `AppContext::open_design(modèle)` (D198, D200).
- [x] 1.4 Éditeur d'essai écrit par `test_apps::copy_test_editor`, et `test_apps::copy_model_editor`, `model_editor_app`, `design_text`, `metamodel_file` (feature `test-support`) ; `ortelia_service::copy_model_editor` retiré (D199).

## 2. Configuration

- [x] 2.1 `ActionDef::ToggleDesign` (clés `label` et `shortcut`), action de la fenêtre, raccourci compté dans l'unicité, barre par défaut avec Ctrl+Shift+D ; `app.json` au format 0.26 (exemples, tests, `CLAUDE.md`) ; `cargo xtask gen-schemas` et test du schéma (deux genres de source, actions) (D202).

## 3. Présentation

- [x] 3.1 Module `design` : `DesignSession` tenue par `AppState`, `Intent::ToggleDesign`, `Intent::Design(Box<Intent>)`, `Intent::CloseDesign`, `AppState::design()`, préparation, applicabilité de `ToggleDesign` (grisée pour un modèle racine réservé) et état coché dans le modèle de menu (D201, D202).
- [x] 3.2 Sortie du mode design avec la boîte « Modifications non enregistrées » de l'application de design, fermeture de la fenêtre principale en deux temps (modèles puis données), langue suivie (D204).
- [x] 3.3 État de session : `design` (taille, position facultative), intention de la géométrie de la fenêtre de design, restauration à l'entrée (D205).
- [x] 3.4 Textes `action-toggle-design` et `design-title` dans les deux catalogues, `Message`, `Message::samples` (D207).
- [x] 3.5 Tests de la présentation : entrée, sortie, modèle racine réservé, classe ajoutée et enregistrée dans une copie, données modifiables et Ctrl+S de chaque application, fermeture en deux temps, langue, état de session (scénarios de `design-mode`, `unsaved-changes`, `session-state`).

## 4. Tests existants

- [x] 4.1 Passer les tests qui ouvraient `examples/model-editor` aux aides de D199 (26 fichiers), et les tests des actions de source à l'éditeur d'essai ; tous les tests passent, captures de l'éditeur inchangées.

## 5. Interface

- [x] 5.1 Fenêtre de design par `show_viewport_immediate` (titre, taille et position gardées, contenu par la fonction de la fenêtre principale, `layout` propre, intentions enveloppées, croix en `CloseDesign`, géométrie remontée), clavier par fenêtre (D203).
- [x] 5.2 Identifiants d'egui salés par application et URI des icônes par application ; test : un clic dans l'arbre de l'éditeur (vue `arbre`, comme celle de l'annuaire) ne touche que la fenêtre de design (D203).
- [x] 5.3 Entrée « Mode design » cochée dans la barre ; tests egui_kittest (fenêtre intégrée, clic dans l'arbre de l'éditeur ; Ctrl+S de chaque fenêtre vérifié par la présentation, les deux fenêtres intégrées lisant les mêmes touches) ; capture `design_window` (scénarios de `design-mode` et `ui-snapshots`).

## 6. Exécutable

- [x] 6.1 Option `--design` (avant ou après le chemin), aide, arguments refusés, avertissement si sans effet ; `tools/launch.sh -- --design examples/annuaire` ; tests de la ligne de commande (D206).

## 7. Documents

- [x] 7.1 `CLAUDE.md` (état, table des documents : plus d'`examples/model-editor`, ressources incluses, éditeur d'essai, lancement de l'éditeur), `docs/architecture-couches.md` (section 36, D197–D207), `docs/feuille-de-route-annuaire-design.md`, `docs/feuille-de-route-editeur-modeles.md`.

## 8. Vérifications

- [x] 8.1 Lancer `ortelia --design examples/annuaire` sous Windows et dans WSLg (`/lancer`) ; test manuel par le porteur du projet.
- [x] 8.2 `/code-review`, puis `/simplify`, puis `/verifier` (`tools/check.sh`) au vert.
