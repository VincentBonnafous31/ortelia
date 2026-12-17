# Spec Delta

## MODIFIED Requirements

### Requirement: Lignes de la boîte de validation
Une ligne de la boîte des problèmes de validation SHALL commencer par le symbole de la sévérité (`✖`, `⚠` ou `ℹ`), suivi de `{objet} — {propriétés} : {message}`, les libellés des propriétés séparés par `, `, ou de `{objet} : {message}` pour un problème sans propriété (en anglais, sans espace avant les deux-points).

#### Scenario: Ligne d'un problème sans propriété
- **WHEN** une contrainte `WARNING` de `Personne` dont la condition est une `InstanceOf` sans chemin, de message `contrainte-prenom-conseille`, n'est pas respectée par `Dupont`, en anglais
- **THEN** la ligne de la boîte commence par `⚠ Dupont: `

#### Scenario: Ligne d'un problème sur deux propriétés
- **WHEN** dans l'éditeur, un attribut `taille` a une borne inférieure de 3 et une borne supérieure de 2, en français
- **THEN** la ligne de son problème `bornes` commence par `✖ Attribut taille : Float — Borne inférieure, Borne supérieure : `
