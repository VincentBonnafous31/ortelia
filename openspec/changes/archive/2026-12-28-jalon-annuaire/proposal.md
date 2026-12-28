# Proposal

## Why

L'application 3 est finie quand l'annuaire se refait en mode design, en partant d'un dossier vide et sans éditer de JSON. Chaque geste a ses tests, mais rien ne prouve encore que leur enchaînement va jusqu'au bout, ni que le résultat vaut `examples/annuaire`. C'est le quatrième et dernier changement de l'incrément 23 (`docs/feuille-de-route-annuaire-design.md`).

## What Changes

- Un test refait l'annuaire depuis un dossier vide par les intentions qu'émettent les gestes de l'utilisateur, l'enregistre, le rouvre, puis compare ses fichiers et ce qu'il montre avec `examples/annuaire`.
- Un pas à pas écrit, `docs/pas-a-pas-annuaire.md`, donne les mêmes gestes, dans le même ordre, pour la vérification manuelle.
- Ce qui bloquerait en chemin devait être corrigé ici : rien n'a bloqué, aucun code de l'application ne change.

**Fini quand** : le jalon de l'application 3 est atteint.

**Hors périmètre** : une interface dédiée aux jeux de présentations, aux sélecteurs et aux descripteurs de propriété ; les plugins ; plusieurs fenêtres pour l'application construite ; des gestes plus courts, par exemple pour créer plusieurs attributs à la suite.

## Capabilities

### New Capabilities

- `design-milestone` : l'application d'exemple se refait entièrement en mode design, à l'identique.

### Modified Capabilities

Aucune.

## Impact

- `ortelia-presentation` : un module de tests, `preview/tests/milestone.rs`, et quelques fonctions d'aide des tests rendues visibles.
- Documents : `docs/pas-a-pas-annuaire.md`, `CLAUDE.md`, feuilles de route, `docs/architecture-couches.md`.
- Formats de fichiers, dépendances et exécutable inchangés.
