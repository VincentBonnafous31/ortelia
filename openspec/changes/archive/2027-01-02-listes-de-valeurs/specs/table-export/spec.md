# Spec Delta

## ADDED Requirements

### Requirement: Liste de valeurs exportée
Une liste de valeurs SHALL être exportée entière. En CSV, ses valeurs SHALL avoir la forme d'une valeur seule (voir « Valeurs du CSV »), séparées comme à l'écran. En JSON, elle SHALL être un tableau de valeurs, même d'une seule. En XML, l'élément SHALL être répété pour chaque valeur.

#### Scenario: CSV
- **WHEN** on exporte en français une station de `seuils` 1,5 et 2,25
- **THEN** sa cellule est `"1,5; 2,25"`, entre guillemets car elle contient le séparateur

#### Scenario: JSON
- **WHEN** on exporte en JSON une station de `tags` `cote`, `vent`
- **THEN** son objet a `"tags"`, un tableau de ces deux textes

#### Scenario: XML
- **WHEN** on exporte cette station en XML
- **THEN** elle a deux éléments `tags`, de textes `cote` et `vent`

#### Scenario: Longue liste
- **WHEN** une station a 150 `tags`
- **THEN** le fichier les contient tous
