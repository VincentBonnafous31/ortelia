# Tâches : contraintes

## 1. Formats : modèle 0.4, `app.json` 0.16, schémas

- [x] 1.1 `UniqueDef.among` en `Vec<AmongDef>` (`ortelia-model::condition::file`), vérification et évaluation inchangées sur les noms ; `APP_FORMAT_VERSION` à `0.16`, `app.json` des exemples, des tests et des textes de test à `0.16` ; tests des scénarios « Nouveaux genres lus », « Ancienne forme de `among` », « Référence de voisinage inconnue » et « Ancienne version » (`0.15` refusée) au vert.
- [x] 1.2 `ConstraintDef` (D68 : `condition`, `severity`, `message`, `feature`, sans `expression`), encore ignoré par la compilation ; `MODEL_FORMAT_VERSION` à `0.4`, fichiers de modèle des exemples, des tests et de `xtask gen-data` à `0.4`. Dans le même pas, pour que le métamodèle décrive toujours ses propres données, `metamodel.model.json` (D76) : `Constraint` à sa nouvelle forme, classes `Condition` (abstraite), `Compare`, `IsSet`, `CompareAttributes`, `InstanceOf`, `Unique`, `Cycle`, `And`, `Or`, `Not`, `Among`, énuméré `CompareOp`, et la contrainte `bornes` avec sa condition. Tests « Version inconnue » (`0.3` refusée), « Ancienne clé `expression` », « Contrainte sans condition » et « Contrainte et conditions » au vert.
- [x] 1.3 `cargo xtask gen-schemas` ; `metamodel_schema.rs` suit le `oneOf` à `_type_` des conditions et `AmongDef` (D76) ; scénarios « Contraintes d'une classe », « Conditions polymorphes » et « Conditions décrites par le métamodèle » au vert ; `cargo xtask gen-schemas --check` passe.
- [x] 1.4 Vérifier que l'écriture d'une source écrit `_type_` pour la condition, contenance simple vers une classe abstraite : l'aller-retour de `metamodel.model.json` (test « Aller-retour des trois exemples ») passe avec sa contrainte.

## 2. Contraintes compilées

- [x] 2.1 Seconde passe de `compile` (D68) : `check_condition` contre la classe avec l'endroit `condition`, `feature` résolu en `Feature`, sévérité `Error` par défaut, drapeau `global` ; type `Constraint` et `Model::constraints_of(class)` (héritées d'abord), `Model::constraints()` ; tests « Contrainte lue », « Sévérité absente ».
- [x] 2.2 Erreurs `ModelError::Constraint`, `ConstraintFeature` et `DuplicateConstraint`, situées dans leur fichier : bras de `user_message()`, exemples dans `message::samples()`, messages dans `model.ftl` (français et anglais) ; tests « Attribut inconnu dans la condition », « Erreur dans une condition imbriquée », « Propriété inconnue », « Nom repris par une sous-classe ».

## 3. Validation des contraintes

- [x] 3.1 `Problem` (D70) : `feature: Option<Feature>`, champ `severity`, genre `ProblemKind::Constraint { name, message }`, `is_global` ; `Display` et message `validation-constraint` (français et anglais, exemple) ; adapter les usages de la présentation et de l'interface pour que tout compile, les tests existants au vert.
- [x] 3.2 Évaluateur avec cache de `Unique` (D71), utilisé par `holds` ; tests des scénarios `Unique` existants inchangés, et test d'un package de 10 000 classes aux noms distincts (une valeur en double détectée, une seule table construite par conteneur).
- [x] 3.3 `validate` : contraintes de `constraints_of` après les règles intégrées, avec l'évaluateur du document ; `validate_object` : contraintes non globales avec la copie de travail ; tests « Contrainte d'une classe abstraite », « Borne inférieure trop grande », « Contrainte sans propriété », « Contrainte respectée », « Règle intégrée avant une contrainte », « Borne saisie sans appliquer », « Nom en double saisi sans appliquer », « Super-classe choisie sans appliquer ».

## 4. Contraintes du métamodèle

- [x] 4.1 Contraintes `bornes`, `cycleHeritage`, `packageUnique` et `identifiantObligatoire` dans `metamodel.model.json`, avec leurs clés de message (D76) ; tests des scénarios « Bornes absentes », « Borne inférieure au-delà de la borne supérieure par défaut », « Borne supérieure illimitée », « Cycle indirect », « Classe et énuméré de même nom », « Packages voisins de même nom », « Identifiant facultatif », « Exemples sans problème ».

## 5. Présentation : sévérités et messages

- [x] 5.1 `Severity::gravity()` ; `ValidationState` : `marked` par sévérité la plus grave, remontée bornée, compteurs par sévérité (D72) ; `TreeRef::marked` et `Banner::marked` en `Option<Severity>` ; tests « Classe au nom invalide », « Descendant caché par un nœud replié », « Erreur corrigée », « Avertissement », « La plus grave l'emporte ».
- [x] 5.2 Message d'un problème de contrainte par libellé (`#clé#` s'il manque), lignes sans propriété (`validation-line-object`, `validation-banner-line-object`), symbole de sévérité en tête des lignes de la boîte, titre `Problèmes de validation` ; messages dans `ui.ftl` (français et anglais), `Message` et `Message::samples` ; tests « Message traduit », « Sans message », « Contrainte sans message », « Ligne d'un problème », « Ligne d'un problème sans propriété », « Titre de la boîte en anglais », « Problème sans propriété » du bandeau.
- [x] 5.3 Compteurs par sévérité (`validation-count-errors`, `-warnings`, `-infos`, joints par ` · `) dans la barre d'état et le bandeau, `validation_count` dès un problème de toute sévérité ; avertissements de la configuration renommés (D74) ; tests « Plusieurs sévérités », « Avertissements seuls », « Barre d'état en français et en anglais », « Une erreur », « Un avertissement », « Plusieurs avertissements », « Erreur et avertissement », « Avertissement d'une contrainte ».

## 6. Libellés des messages des contraintes

- [x] 6.1 `ortelia-config` : clés `message` des contraintes comptées parmi les clés libres (D73) ; tests « Clé du message d'une contrainte » et « Faute de frappe » inchangé.
- [x] 6.2 Présentation : messages des contraintes ajoutés aux libellés vérifiés au lancement et au changement de langue ; tests « Message d'une contrainte manquant » et « Message en anglais ».

## 7. Interface egui

- [x] 7.1 Vérifier les glyphes `⚠`, `ℹ`, `≤`, `≥`, `≠` dans les polices d'egui 0.37 (`fc-query` sur `epaint_default_fonts`), et retenir les replis de D75 pour ceux qui manquent ; reporter le choix dans les catalogues et dans D75.
- [x] 7.2 `icons/warning.svg` et `icons/info.svg` dessinés pour Ortelia, enregistrés avec `error.svg` ; `icon::draw(ui, icône, Option<Severity>)` pour l'arbre et le bandeau ; tests egui_kittest « Marque peinte » et « Marque d'avertissement peinte ».
- [x] 7.3 Barre d'état, bandeau et boîte : nouveaux textes ; tests egui_kittest « Champ encadré » (inchangé) et « Champ d'un avertissement » (texte du bandeau, infobulle du champ `lowerBound`) ; captures existantes au vert (sinon regarder l'écart et mettre à jour la référence s'il est attendu).

## 8. Éditeur de modèles

- [x] 8.1 `examples/model-editor/app.json` (D77) : présentations des conditions et de `Among` (gabarits, icône `condition`, nouveau SVG), libellés de `CompareOp`, des nouveaux attributs et des messages des contraintes (français et anglais), `Constraint.expression` retiré ; aucun avertissement de configuration à l'ouverture de l'éditeur, sur l'annuaire et sur une copie qui lit `metamodel.model.json`.
- [x] 8.2 Tests de la présentation : « Contrainte du métamodèle », « Libellés d'une comparaison », « Libellés en anglais », « Sévérité modifiée », et les scénarios de « Validation dans l'éditeur » (« Classe super-classe d'elle-même », « Borne inférieure supérieure à la borne supérieure », « Deux classes de même nom », « Identifiant facultatif »).
- [x] 8.3 Capture `model_editor_constraint_warning` (prenom identifiant, sélectionné, appliqué) ; image regardée avant d'être versionnée.

## 9. Documents

- [x] 9.1 `docs/architecture-couches.md` : contraintes compilées dans le modèle, problème d'une contrainte, index de `Unique`, sévérités dans la présentation, messages par libellé, `among` en objets (D68 à D77).
- [x] 9.2 `CLAUDE.md` (état : `contraintes` terminé, incrément 11 terminé ; formats 0.4 et 0.16 ; marques de sévérité dans les conventions egui ; tableau des documents) ; `docs/feuille-de-route-editeur-modeles.md` (avancement, incrément 11 terminé).
- [x] 9.3 Essai manuel par le porteur du projet (`/lancer -- examples/model-editor`, sur une copie de `examples`) : super-classe d'elle-même, bornes inversées, identifiant facultatif.

## 10. Revue et vérification

- [x] 10.1 `/code-review` sur le diff.
- [x] 10.2 `/simplify`.
- [x] 10.3 `/verifier` (`tools/check.sh` : format, clippy pour Linux et Windows, tests, règle des couches, schémas, test de fumée).

## Workflow follow-up

- Archiver le changement (`/openspec-archive-change`) après l'essai du porteur du projet.
