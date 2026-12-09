# Tâches : édition d'un contenu dans le formulaire

## 1. Ordre d'une référence et format des modèles (ortelia-model)

- [x] 1.1 Version du format des fichiers de modèle à `0.6`, et `formatVersion` à `0.6` dans `examples/annuaire/annuaire.model.json`, `examples/reseau-meteo/reseau.model.json`, `examples/model-editor/metamodel.model.json`, `examples/model-editor/editor.model.json` et dans tous les tests qui citent `0.5` ; test « Version inconnue » (`0.5` refusé en citant `0.5` et `0.6`) ; `cargo test --workspace` au vert.
- [x] 1.2 Clé `ordered` de `ReferenceFile` (`true` par défaut, doc `///` écrite pour l'utilisateur), gardée par la compilation (`Reference::ordered()`, D118) ; tests « Ordre par défaut » et « Liste non ordonnée » (trois objets relus puis écrits dans le même ordre) ; `cargo xtask gen-schemas` puis test « Clé `ordered` » sur `schemas/model.schema.json`.
- [x] 1.3 Métamodèle : attribut `Reference.ordered` (`Boolean`, valeur par défaut `true`) et valeur par défaut `0.6` de `Model.formatVersion` ; tests `metamodel_schema` et « Ordre dans le métamodèle », « Valeur par défaut égale à la version lue », « Modèle vide de l'éditeur » et « Nouveau modèle » (`formatVersion` `0.6`).

## 2. Brouillon d'un contenu (ortelia-model, module `draft`)

- [x] 2.1 `Draft::copy(store, parent, reference)` (une branche vide donne un brouillon vide) : `Store` propre dont la racine tient lieu de l'objet copié, têtes, table des identifiants du document vers ceux du brouillon, références non contenantes recopiées par l'identifiant de leur cible (D120) ; tests : valeurs et enfants recopiés, lien résolu devenu identifiant, référence non résolue gardée, table complète.
- [x] 2.2 Opérations du brouillon : créer un objet (fin d'une liste ou référence simple, valeurs par défaut de sa classe), retirer un objet et son contenu, monter et descendre, donner ou effacer une valeur, désigner une cible par identifiant ; tests de chaque opération, borne supérieure d'une liste comprise.
- [x] 2.3 `Draft::change_class` selon D122 (valeurs de même nom et de même type, références de même nom et de même genre, enveloppement dans la première contenance qui accepte l'ancienne classe, sinon retrait) ; tests sur le métamodèle : `Compare` → `IsSet` (chemin gardé), `Or` → `And` (quatre conditions gardées dans l'ordre), `Compare` → `Not` (enveloppée), `Not` → `Cycle` (contenu perdu).
- [x] 2.4 `Draft::into_fragment` intégré par `Edit::replace` : test d'un brouillon modifié greffé dans une contrainte, un seul `Change::Replaced` dans la transaction, cible d'une `InstanceOf` reliée par son identifiant à la fin de la transaction (D57).

## 3. Champ d'un contenu dans la configuration (ortelia-config)

- [x] 3.1 `APP_FORMAT_VERSION` à `0.20`, et `formatVersion` à `0.20` dans `examples/annuaire/app.json`, `examples/model-editor/app.json` et tous les tests qui citent `0.19` ; test « Ancienne version » (`0.19` refusé en citant `0.19` et `0.20`) ; schémas régénérés par `cargo xtask gen-schemas`.
- [x] 3.2 Champ dont le chemin nomme une référence de contenance vérifié en `CheckedElement::Content` (D119), `Shown` inchangé ; erreur située `ConfigError::ContentWidget` pour un widget déclaré, avec son message dans `config.ftl` (français et anglais) et son exemple dans `message::samples()` ; tests « Champ d'une référence de contenance » et « Widget d'un contenu », test de couverture des messages au vert.

## 4. Contenu dans la présentation (ortelia-presentation)

- [x] 4.1 Cellule `FormCell::Content` dans la grille, et formulaire d'une ligne par classe (`RowForm`, D123 : champs à la suite, groupes aplatis, ni séparateur ni texte fixe, champs de contenu à part, contenances ajoutées au formulaire déduit) ; tests « Ligne d'une comparaison » et « Ligne d'une négation ».
- [x] 4.2 Lignes d'un contenu lues dans le document (`ContentLine` : `Row`, `Empty`, `Add`), recalculées avec les placements (D112), classes proposées avec leurs libellés ; tests « Condition de `bornes` », « Formulaire sans objet », « Classes d'une condition », « Classes en anglais », « Bouts de la liste », « Liste non ordonnée », « Liste à sa borne supérieure » et « Source en lecture seule ».
- [x] 4.3 Propriétaire des intentions de champ (`Owner`, D124), intentions `ContentClass`, `ContentAdd`, `ContentRemove` et `ContentMove`, brouillon créé au premier changement avec traduction des identifiants (`ContentId`, D121), saisie et calendrier rangés sous leur propriétaire ; tests « Condition d'une contrainte neuve », « Condition retirée », « Comparaison ajoutée à un `Ou` », « Ligne retirée », « Une seule classe possible », « Chemin gardé », « Conditions gardées », « Comparaison enveloppée », « Enveloppement non défait », « Condition descendue » et « Objet ajouté à un contenu ».
- [x] 4.4 Contenu dans la copie de travail : boutons Appliquer et Annuler, Annuler, boîte « Modifications non appliquées », objet montré supprimé ; Appliquer en une transaction avec `Edit::replace` par brouillon (D125) ; tests « Valeur saisie dans une ligne », « Annuler », « Autre sélection », « Nom et condition appliqués ensemble », « Classe d'une instance », « Contenu non modifié », source modifiée après Appliquer, et rechargement d'une source toujours non modifié.
- [x] 4.5 Validation des objets des brouillons (`validate_object` sur le `Store` du brouillon, D126), problèmes répartis entre les champs et la liste des classes d'une ligne, comptés par le bandeau ; tests « `Ou` sans condition », « Chemin vide » et « Objet d'un contenu ».
- [x] 4.6 Messages Fluent `Classe`, `Ajouter`, `Retirer`, `Monter` et `Descendre` (anglais `Class`, `Add`, `Remove`, `Move up`, `Move down`) dans les deux `ui.ftl`, dans `Message` et dans `Message::samples` ; tests de `texts` au vert.

## 5. Dessin des lignes (ortelia-ui-egui)

- [x] 5.1 Dessin d'une cellule de contenu (D127) : lignes en retrait, `horizontal_wrapped`, liste des classes, champs d'une ligne avec leur propriétaire, boutons à symboles nommés, bouton d'ajout en menu ou bouton simple, `id_salt` par cellule, ligne et attribut ; tests egui_kittest « Lignes décalées », « Ajout depuis l'interface », « Boutons d'une ligne en français » et « Boutons d'une ligne en anglais », et un test où la frappe dans une ligne garde le focus après la copie.

## 6. Éditeur de modèles (examples/model-editor)

- [x] 6.1 `app.json` de l'éditeur (D128) : `"tree": { "children": [] }` et formulaire déclaré de `Constraint`, libellés `Constraint.condition` et `Reference.ordered` en français et en anglais ; tests de `model_editor_tests.rs` : « Contrainte du métamodèle », « Formulaire d'une contrainte », « Libellés d'une comparaison », « Libellés en anglais », « Sévérité modifiée », « Référence sélectionnée » (case `Ordonnée` indéterminée), « Référence créée ordonnée », « Valeurs écrites dans le fichier du modèle » et « Modèle neuf enregistré » (format `0.6`).
- [x] 6.2 Test « Copie de `bornes` » (critère « Fini quand ») : contrainte `bornesCopie` construite dans le formulaire sur une copie de `examples`, appliquée sans problème de validation, enregistrée, fichier compilé avec la même condition que `bornes`.
- [x] 6.3 Capture `model_editor_constraint` (contrainte `bornes` sélectionnée), produite dans WSL2 par `UPDATE_SNAPSHOTS=1` et regardée avant d'être versionnée ; les captures de l'éditeur qui montrent le formulaire d'une référence (case `Ordonnée` ajoutée) sont regardées et mises à jour, les autres restent identiques.

## 7. Propriétés d'une contrainte déduites de sa condition (D130)

- [x] 7.1 `ortelia-model` : clé `feature` retirée de la contrainte d'un fichier de modèle (`ConstraintFile`, refusée comme clé inconnue) ; propriétés d'une contrainte calculées par la compilation (`Constraint::features()`, premiers maillons des chemins de la condition à toute profondeur, chacune une fois, dans l'ordre des propriétés de la classe) ; `ModelError::ConstraintFeature` retirée avec son exemple et ses messages de `model.ftl` ; tests « Ancienne clé `feature` », « Propriété inconnue », « Propriétés de `bornes` », « Chemin à travers une référence », « Propriété héritée », « Chemins de chaque genre de condition », « Condition sans chemin »
- [x] 7.2 Validation : problème d'une contrainte sans `feature`, `ProblemKind::Constraint` qui porte les propriétés partagées (`Arc<[Feature]>`), `Problem::features()` ; tests « Borne inférieure trop grande », « Contrainte sans propriété », « Contrainte sur deux propriétés » et ceux des contraintes du métamodèle (« Identifiant facultatif », « Motif d'un entier », « Minimum d'une date »)
- [x] 7.3 Métamodèle : `Constraint.feature` retiré, et la clé `feature` des neuf contraintes ; `cargo xtask gen-schemas` (schéma des fichiers de modèle sans `feature`) et test `metamodel_schema` ; test du scénario « Contraintes d'une classe » du schéma
- [x] 7.4 Présentation : un champ donne les problèmes dont sa propriété fait partie (champs de l'objet montré et des lignes d'un contenu) ; libellés des propriétés séparés par `, ` dans le bandeau et la boîte de validation ; tests « Problème sur deux propriétés », « Problème sans propriété », « Bornes inversées », « Avertissement d'une contrainte », « Ligne d'un problème sur deux propriétés », « Ligne d'un problème sans propriété » ; tests existants qui construisent une contrainte avec `feature` mis à jour
- [x] 7.5 Éditeur : champ `Propriété` retiré du formulaire de `Constraint` dans `examples/model-editor/app.json` (et son libellé s'il ne sert plus) ; tests « Formulaire d'une contrainte » et « Copie de `bornes` » sans propriété ; captures de l'éditeur regardées et mises à jour (`model_editor_constraint`, `model_editor_constraint_warning`) ; documents : `docs/architecture-couches.md` (D130 au § 28), `CLAUDE.md` (contraintes sans `feature`), spécifications citées dans `CLAUDE.md`

- [x] 7.6 Brouillon abandonné quand son contenu change ailleurs (D131) : révision vérifiée et lecture du journal dans la vue, boîte « Contenu modifié ailleurs » (messages `dialog-content-changed` en français et en anglais), tests « Contenu modifié ailleurs » et « Changement hors du contenu » ; `Draft::move_by` sans panique sur un objet mort ; problèmes d'une contrainte qui lit un contenu copié retenus jusqu'à Appliquer

## 8. Documents et vérifications

- [x] 8.1 `docs/architecture-couches.md` (§ 28, D118 à D129), `CLAUDE.md` (état, formats 0.6 et 0.20, formulaire d'une contrainte dans l'éditeur, conventions egui des lignes d'un contenu) et `docs/feuille-de-route-editeur-modeles.md` (point 3 réécrit : arbre arrêté aux contraintes, condition éditée dans le formulaire, sous-menus par sous-classe abandonnés) ; relecture des trois documents.
- [x] 8.2 `/code-review` sur le diff, `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy Linux et Windows, tests, règle des couches, schémas, test de fumée) ; test manuel de l'éditeur par l'utilisateur sur une copie de `examples` (`tools/launch.sh -- ~/examples-copie/model-editor`).

## Workflow follow-up

- Archiver le changement (`/openspec-archive-change edition-contenu`) après la revue et le test manuel.
- L'incrément 13 est alors terminé : faire le point sur la feuille de route de l'éditeur de modèles.
