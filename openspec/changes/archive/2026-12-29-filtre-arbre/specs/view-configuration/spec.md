## ADDED Requirements

### Requirement: Filtre d'un arbre dans sa configuration
Le groupe des boutons d'un arbre SHALL se nommer `Bandeau` (`Band` en anglais) et proposer aussi une case `Filtrer` (`Filter`), avec les règles des autres cases : elle écrit `filter` à `true`, ou retire la clé.

#### Scenario: Filtre coché
- **WHEN** on coche `Filtrer` dans la configuration de l'arbre de l'annuaire, et qu'on applique
- **THEN** son widget a `filter` à `true`, et l'arbre a un filtre
