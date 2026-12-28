## Why

Neuf fichiers Rust dépassent 2 000 lignes, dont cinq de code (`form.rs`, `compile.rs`, `check.rs`, `app.rs` et le `lib.rs` de la présentation, jusqu'à 3 890 lignes). Chacun mêle plusieurs responsabilités : on y cherche longtemps, et un agent de code doit en lire une grande part pour en changer peu. Les tests qui passent par toute l'application sont posés à la racine de leur crate, au milieu des modules. Enfin, la crate `ortelia-expr` est vide depuis le début du projet.

Le changement se rattache au thème « En cours : ménage » de la feuille de route.

## What Changes

- Les cinq fichiers de code sont découpés en sous-modules, un par responsabilité. Le code est déplacé, non réécrit.
- Les quatre fichiers de tests les plus longs sont découpés selon leurs sections actuelles.
- Les tests qui passent par toute l'application sont rangés dans `src/tests/`, dans `ortelia-presentation` et `ortelia-ui-egui`. Les tests d'un module restent à côté de lui.
- La crate vide `ortelia-expr` est retirée du workspace. Elle reviendra le jour où un langage d'expressions sera décidé.

Fini quand : aucun fichier Rust du dépôt ne dépasse 2 000 lignes, chaque module dit son rôle dans son en-tête, les mêmes tests passent en même nombre, et l'API publique des crates est la même.

**Hors périmètre** : tout changement de comportement, de format ou de texte ; la réécriture d'une fonction longue ; le découpage des fichiers de moins de 2 000 lignes ; toute optimisation.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `layered-workspace` : la couche 1 ne contient plus que `ortelia-config`.

## Impact

- `ortelia-model` (`metamodel/compile`, tests du document), `ortelia-config` (`app`, `check`, tests), `ortelia-presentation` (racine, `form`, tests), `ortelia-ui-egui` (tests).
- `ortelia-service` perd sa dépendance à `ortelia-expr`. La table des couches de `xtask`, `AGENTS.md`, `docs/architecture.md`, `docs/feuille-de-route.md` et `openspec/config.yaml` suivent.
- Aucun format, aucun schéma JSON, aucune capture d'image ne change.
