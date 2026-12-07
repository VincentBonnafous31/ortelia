# Tâches : conditions étendues

## 1. Déplacement dans `ortelia-model` (comportement inchangé)

- [x] 1.1 Déplacer `is_ordered` et `parse_storable` de `ortelia-config::features` vers `ortelia-model::value` ; la configuration les importe de là.
- [x] 1.2 Module `ortelia-model::condition` : déplacer les définitions (`condition/file.rs`, dérivation `JsonSchema` derrière la feature `json-schema`), réexportées par `ortelia-config` ; `cargo xtask gen-schemas --check` ne signale aucune différence.
- [x] 1.3 `CheckedCondition` en `Target { via, feature }` (`Feature` de `validation`), `check_condition` dans `condition/check.rs`, avec `ConditionError { location, kind }` et ses genres d'aujourd'hui ; `ToUserMessage`, exemples dans `message::samples()`, messages dans `model.ftl` (français et anglais).
- [x] 1.4 `ConfigError::Condition { class, error }` à la place des cinq erreurs de condition : bras de `user_message()`, exemple, message `config-condition` (français et anglais) ; règles d'icône (`icon.rs`) branchées sur la vérification du modèle.
- [x] 1.5 Méthodes `Edits::value` et `Edits::link`, utilisées par `validate_object` ; évaluation dans `condition/eval.rs` (`holds(condition, store, obj, edits)`, `order(&Value, &Value)`) ; `object_icon` de la présentation l'appelle avec `Edits::default()`, le module `condition` de la présentation disparaît.
- [x] 1.6 Déplacer les tests des conditions (vérification et évaluation) dans `ortelia-model`, adapter ceux de `ortelia-config` et de la présentation aux nouveaux messages ; tous les tests passent.

## 2. Chemins pointés

- [x] 2.1 Vérification d'un chemin maillon par maillon (référence simple, classe cible), erreurs `UnknownSegment` (classe atteinte) et `ListInPath`, messages.
- [x] 2.2 Évaluation d'un chemin : lien résolu, enfant unique d'une référence contenante, arrêt sur un maillon vide ou non résolu ; `IsSet` d'une référence non résolue sans chemin inchangé.
- [x] 2.3 Tests des scénarios « Chemin à travers les références » (attribut de l'objet désigné, maillon inconnu, liste dans un chemin, maillon non résolu), sur le métamodèle et les données de l'éditeur.

## 3. Nouvelles conditions

- [x] 3.1 `CompareAttributes` : définition, vérification (`NotAnAttribute`, `DifferentTypes`, `UnorderedComparison`), évaluation ; tests des scénarios (bornes cohérentes, attribut sans valeur, types différents).
- [x] 3.2 `InstanceOf` : définition, vérification (`UnknownClass`, `NotASingleReference`), évaluation ; tests (type d'un attribut, sous-classe, classe inconnue).
- [x] 3.3 `Unique` : définition, vérification (attribut de la classe, `UnknownSibling` pour `among`), évaluation par nom d'attribut dans la classe de chaque voisin ; tests (nom unique dans un package, voisins de la même liste, valeur absente, référence de voisinage inconnue).
- [x] 3.4 `Cycle` : définition, vérification (`NotASingleReference`, `CycleImpossible`), évaluation avec arrêt sur un objet déjà atteint ; tests (classe super-classe d'elle-même, boucle de deux classes, cycle qui ne passe pas par l'objet, cycle impossible).
- [x] 3.5 Messages des nouvelles erreurs dans `model.ftl` (français et anglais), exemples dans `message::samples()` ; test de l'erreur située (`icon.rules[0].when.conditions[1]`).
- [x] 3.6 Tests de l'évaluation avec une copie de travail (bornes saisies, super-classe choisie).

## 4. Format 0.15 et schémas

- [x] 4.1 `APP_FORMAT_VERSION` à `0.15` ; `app.json` des exemples, des tests et des textes de test à `0.15` ; test de l'ancienne version (`0.14` refusée).
- [x] 4.2 `cargo xtask gen-schemas` ; test du scénario « Conditions polymorphes » du schéma de `app.json` ; schéma des modèles inchangé.
- [x] 4.3 Éditeur de modèles : une décoration de `Reference` qui marque une référence dont le type est une classe abstraite (`Compare` de `type.abstract` égal à `true`, icône existante de la classe abstraite), testée par la présentation ; aucune référence des exemples n'ayant un type abstrait, les captures ne changent pas (le vérifier).

## 5. Documents

- [x] 5.1 `docs/architecture-couches.md` : conditions dans le modèle, chemins, nouvelles conditions, copie de travail, erreurs (D62 à D67) ; D48 renvoie à la nouvelle section.
- [x] 5.2 `CLAUDE.md` (état, format 0.15, conditions dans `ortelia-model`) ; `docs/feuille-de-route-editeur-modeles.md` (étape « Contraintes » coupée en `conditions-etendues` et `contraintes`, avancement).

## 6. Revue et vérification

- [x] 6.1 `/code-review` sur le diff.
- [x] 6.2 `/simplify`.
- [x] 6.3 `/verifier` (`tools/check.sh` : format, clippy pour Linux et Windows, tests, règle des couches, schémas, test de fumée).
