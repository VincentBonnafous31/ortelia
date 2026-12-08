# Tâches : menus

## 1. Format : entrées de menu et `app.json` 0.17

- [x] 1.1 `ortelia-config` (D78) : `MenuEntryDef` (`Menu`, `Item`, `Separator`, `Languages`), `toolbar` et `contextMenu` des widgets et `WindowDef::menu` (facultatif) en `Vec<MenuEntryDef>` ; `APP_FORMAT_VERSION` à `0.17` ; `examples/annuaire/app.json`, `examples/model-editor/app.json` (entrées en `Item`, sans encore de sous-menu ni de barre), `app.json` des tests et des textes de test réécrits. Tests de lecture « Genre inconnu » et « Menu sans libellé » (entrées), « Ancienne forme » et « Ancienne version » (`0.16` refusée) au vert.
- [x] 1.2 `check.rs` (D80, première partie) : `CheckedMenuEntry` (`Item(usize)`, `Menu { label, entries }`, `Separator`, `Languages`), parcours récursif d'une liste d'entrées d'un widget (action inconnue, action deux fois dans la même liste), `CheckedMenuEntry::actions()` en profondeur pour l'applicabilité au widget et l'unicité des raccourcis ; la présentation et l'interface lisent pour l'instant les actions à plat par `actions()`, et les tests existants restent au vert. Tests « Action inconnue », « Action citée deux fois », « Même action dans deux sous-menus », « Même raccourci dans un sous-menu ».
- [x] 1.3 `cargo xtask gen-schemas`, puis `cargo xtask gen-schemas --check` passe.

## 2. Vérification : actions de la fenêtre, barre de menus, raccourcis

- [x] 2.1 `ActionDef::SaveAll` et `ActionDef::Quit` (`WindowActionDef` : `id`, `label` et `shortcut` facultatifs), `CheckedActionKind::SaveAll` et `Quit`, `CheckedAction::label` en `Option<String>`, `needs_widget()` (D79) ; tests « Enregistrer sans libellé » et « Classe sur Quitter ».
- [x] 2.2 Structure des menus et barre (D80) : `Menu` vide, `Languages` hors d'un menu, entrée du premier niveau de `window.menu` qui n'est pas un `Menu`, action inconnue ou action d'un widget dans la barre ; nouvelles variantes de `ConfigError` avec leur bras dans `user_message()`, leur exemple dans `message::samples()` et leur message dans `config.ftl` (français et anglais) ; tests « Menu vide », « Langues au premier niveau d'un menu contextuel », « Entrée hors d'un menu », « Suppression dans la barre ».
- [x] 2.3 Raccourcis (D80) : fin de `ReservedShortcut` (variante, message, exemple), passe des raccourcis des actions de la fenêtre contre toutes les autres actions, barre par défaut comptée comme `SaveAll` de `Ctrl+S` sans `window.menu` ; erreur `WindowShortcutTaken` (message, exemple) ; tests « Raccourci d'Ortelia », « Ctrl+S pris deux fois », « Ctrl+S avec la barre par défaut », « Raccourcis de l'annuaire » inchangé.
- [x] 2.4 Clés des libellés des `Menu` comptées parmi les clés libres citées (D81) ; test « Clé du libellé d'un menu » (`labels`).
- [x] 2.5 `examples/model-editor/app.json` (D84) : actions `enregistrer` (`SaveAll`, `Ctrl+S`) et `quitter` (`Quit`), `window.menu` (`menu.fichier`, `menu.affichage`, `menu.langue`), sous-menu `menu.nouveau` des créations dans le menu contextuel de l'arbre, puis séparateur et `supprimer`, libellés `menu.*` en français et en anglais ; tests « Barre de l'éditeur de modèles » et « Actions de la fenêtre de l'éditeur » (`app-config`) ; l'éditeur s'ouvre sans avertissement.

## 3. Présentation : modèle de menu

- [x] 3.1 Module `menu` de `ortelia-presentation` (D81) : `MenuNode`, `MenuLabel`, constructeur récursif en mode gris ; barre par défaut construite à l'ouverture avec ses deux actions implicites ; `AppState::menu_bar()` remplace `AppState::menu()` et `MenuViewModel` ; toute entrée inactive pendant une boîte ; l'interface adaptée pour dessiner la barre par `MenuNode` (premier niveau et entrées simples), ses tests existants au vert. Tests « Barre de l'annuaire », « Enregistrer grisé », « Enregistrer actif », « Une seule langue », « Trois niveaux », « Barre de l'éditeur de modèles » (`menus`), « Menu de l'annuaire » (`data-saving`, `ui-language`), « Langues placées par l'éditeur », « Barre sans langues », « Menu en anglais » et « Action Quitter sans libellé » (`ui-texts`), « Barre en anglais » (`model-editor`).
- [x] 3.2 Applicabilité et intentions des actions de la fenêtre (D79) : `SaveAll` selon les modifications, `Quit` toujours, intention `Intent::Save` ou `Intent::RequestClose` portée par l'entrée ; tests « Enregistrer depuis un menu contextuel » et « Rien à enregistrer ».
- [x] 3.3 `AppState::toolbar` et `AppState::context_menu` en `MenuNode` (mode gris pour le bandeau, élagage pour le menu contextuel : entrées, sous-menus vides, séparateurs) ; l'interface adaptée à plat pour rester compilable. Tests « Classe dans l'éditeur », « Littéral dans l'éditeur », « Type de base dans l'éditeur », « Séparateur du menu Fichier de l'éditeur », « Menu d'une classe », « Menu du modèle » (`model-editor`), « Modèle de l'éditeur » (`actions`), bandeau et menus de l'annuaire inchangés.
- [x] 3.4 Libellés (D81) : libellés des actions citées par une entrée, barre comprise, et des `Menu` déclarés, cherchés à l'ouverture et au changement de langue, `#clé#` et avertissement s'ils manquent ; tests « Clé libre d'un menu », « Libellé d'un menu manquant », « Libellé d'une action manquant » inchangé.
- [x] 3.5 Raccourcis (D82) : `AppState::shortcuts(view)` sur les actions des entrées, sous-menus compris ; `AppState::window_shortcuts()` (actions de la fenêtre citées, qui s'appliquent, vide pendant une boîte) ; tests de présentation « Action d'un sous-menu », « Raccourci de Quitter », « Action citée nulle part ».
- [x] 3.6 `docs/architecture-couches.md`, § 16 : paragraphe « Menus » et décisions D78 à D83 (D85).

## 4. Interface egui

- [x] 4.1 `draw_entries` récursif du module `menu` (D83) : `Item`, `Separator`, `Menu` par `menu_button` (sous-menu dans un menu, bouton déroulant dans le bandeau), `Language` ; barre, bandeau (infobulle du raccourci) et menu contextuel dessinés par elle, intentions portées par les nœuds. Tests egui_kittest « Quitter dans la barre », « Entrée d'un sous-menu contextuel », « Bouton déroulant », « Clic sur Enregistrer », « Choix de l'anglais », « Bouton du bandeau », « Clic droit dans l'arbre » au vert.
- [x] 4.2 Raccourcis de la fenêtre (D82) : `menu::window_shortcut_intents` remplace `shortcut_intent`, lus avant ceux de la vue focalisée (après la relecture : ils sont exacts, Maj et Alt en trop refusés), seuls ceux qui ont Ctrl ou Alt pendant la saisie dans un champ ; tests egui_kittest « Ctrl+S », « Ctrl+S dans un champ », « Enregistrer déclaré par l'éditeur », « Suppr dans la table » et « Suppr dans un champ du formulaire » inchangés, « Action d'un sous-menu » de bout en bout.
- [x] 4.3 Captures : celles de l'annuaire inchangées (aucune mise à jour) ; nouvelle capture `model_editor_submenu` (clic droit sur `Classe : Personne`, ouverture de `Nouveau`), image regardée avant d'être versionnée ; `tree_context_menu` et les captures de l'éditeur au vert, ou mises à jour après examen si l'écart est attendu.
- [x] 4.4 `CLAUDE.md` (état, format 0.17 des exemples, conventions egui des menus : dessin récursif, `menu_button`, raccourcis de la fenêtre) et `docs/feuille-de-route-editeur-modeles.md` (avancement de l'incrément 12 : `menus` fait).

## 5. Vérifications

- [x] 5.1 Essai manuel avec `/lancer` : l'annuaire (barre par défaut, bandeau, menus contextuels, Ctrl+S, Quitter) et l'éditeur de modèles (barre déclarée en français et en anglais, sous-menu « Nouveau », Ctrl+S) ; journal sans erreur.
- [x] 5.2 `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, clippy Linux et Windows, tests, règle des couches, schémas, test de fumée) au vert.

## Workflow follow-up

- Commit sur la branche `menus` et pull request, à la demande du porteur du projet.
- Archivage du changement (`/openspec-archive-change`) après la fusion, puis vérification des spécifications fusionnées.
