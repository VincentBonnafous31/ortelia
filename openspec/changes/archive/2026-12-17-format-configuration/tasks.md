# Tâches : format de la configuration

Les commandes `cargo` se lancent dans WSL2 avec `CARGO_TARGET_DIR=~/target/ortelia`. Après chaque changement des types de lecture : `cargo xtask gen-schemas`, et le schéma versionné avec le code.

## 1. Langues, poids et séparateur (`ortelia-config`)

- [x] 1.1 Avant tout changement, test de `ortelia-presentation` qui relève, pour l'annuaire et l'application de design, dans les deux langues, le titre, les menus, les en-têtes, les champs, les groupes et les libellés d'objets, et les compare à un relevé versionné avec le test ; il passe sur le format 0.26, et reste inchangé jusqu'à la fin.
- [x] 1.2 Version `0.27` et `languages` en objets `{ "code" }`, dans les types, les deux `app.json` et les tests ; tests : ancienne version, ancienne forme, liste vide, doublon.
- [x] 1.3 `weight` sur `ViewDef` et `SplitDef` à la place de `weights`, moyenne pour un enfant sans poids, erreur qui cite l'enfant, textes Fluent et exemple ; tests des scénarios « Poids d'une vue ou d'un split » et « Parts calculées depuis les poids » (D221).
- [x] 1.4 `MenuSeparator` dans les entrées de menu ; tests : ancien séparateur refusé dans un menu, gardé dans un formulaire, et aucun `_type_` du schéma porté par deux objets (D222).

## 2. Libellés (`ortelia-model`, `ortelia-config`, `ortelia-presentation`)

- [x] 2.1 `Element` public et `ElementNames::find` ; tests : classe, propriété, littéral, nom complet, suffixe, nom inconnu, nom ambigu (D219).
- [x] 2.2 `ElementLabel` et `TextLabel` dans les types de lecture, vérification et `Labels` à deux tables, erreurs et avertissements avec leurs textes Fluent dans les deux langues et leurs exemples ; deux `app.json` et métamodèle convertis, clés à tirets ; tests de `ortelia-config` des scénarios de `labels` et de `app-config` (D218, D220, D226).
- [x] 2.3 `LabelLookup` par élément, `designating_class_names` et `designating_enum_names` retirées, libellés du document des problèmes par élément ; tests : sous-classe qui renomme, classes homonymes, libellé manquant, élément cité comme un texte, et relevé de 1.1 inchangé (D219).
- [x] 2.4 Configurations des tests converties dans toutes les crates et dans `test_apps` ; vérifier par une recherche qu'il ne reste ni groupe par langue, ni clé de texte à point, hors des tests de refus.

## 3. Application vide

- [x] 3.1 `model`, `model.root` et `window.content` facultatifs ; `NoModel` et `NoRoot`, textes Fluent et exemples ; tests des scénarios « Déclaration qui demande un modèle » et « Déclaration qui demande une racine » (D223, D224).
- [x] 3.2 `Model::empty`, `Document::without_root`, ouverture et reconstruction ; tests des scénarios « Ouverture sans modèle ou sans racine » (`ortelia-model`, `ortelia-service`) (D223).
- [x] 3.3 Disposition facultative dans la présentation, mode design grisé sans modèle, application sans racine en mode design, `--design` sans effet et journalisé ; tests des scénarios de `window-layout`, `design-mode` et `app-launch`, et parcours complet d'une application vide : langue, état de session, fermeture (D223, D225).
- [x] 3.4 Fenêtre sans contenu dans l'interface ; test egui_kittest du scénario « Fenêtre vide », menus ouverts compris (D225).

## 4. Documentation

- [x] 4.1 `CLAUDE.md` (état, table des documents, formats, clés citées), section 38 de `docs/architecture-couches.md` (D218 à D226), `docs/feuille-de-route-annuaire-design.md` (incrément 18 : les deux changements, les points tranchés) ; vérifier par une recherche qu'aucun document courant ne montre l'ancien format, hors de l'historique des incréments.

## 5. Vérifications

- [x] 5.1 `cargo xtask gen-schemas --check`, captures d'images inchangées (seule référence mise à jour : `model_editor_constraint`, dont le champ « Message » montre la clé renommée), `table-bench` sans régression sur 100 000 personnes.
- [x] 5.2 `/code-review` sur le diff, `/simplify`, puis `/verifier` (`tools/check.sh`) au vert.
- [x] 5.3 Test manuel par le porteur du projet, sous Windows et dans WSLg : annuaire dans les deux langues, mode design, et une application vide ouverte depuis un `app.json` minimal.
