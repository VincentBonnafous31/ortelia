# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Source lue avec des diagnostics`
- TO: `### Requirement: Source aux données invalides`

## MODIFIED Requirements

### Requirement: Relecture identique
Un fichier écrit puis relu SHALL donner les mêmes objets, dans le même ordre, avec les mêmes classes et les mêmes valeurs, sans erreur.

#### Scenario: Annuaire relu
- **WHEN** la liste de l'annuaire est lue, écrite dans un fichier, puis ce fichier relu
- **THEN** les deux documents ont les mêmes personnes, dans le même ordre, avec les mêmes valeurs, et la relecture n'a aucune erreur

#### Scenario: Réseau météo relu
- **WHEN** `examples/reseau-meteo/reseau-exemple.json` est lu, écrit, puis relu
- **THEN** les deux documents ont les mêmes objets, à toutes les profondeurs, avec les mêmes classes et les mêmes valeurs

### Requirement: Source aux données invalides
Une source dont les données ont des problèmes de validation (un attribut obligatoire absent, une valeur hors d'une facette) SHALL être écrite sans confirmation, telle qu'elle est dans le document : l'écriture ne perd rien, et les problèmes restent signalés par la validation. Une valeur refusée à la lecture fait échouer toute la source, qui n'est alors jamais écrite (voir « Sources écrites par Enregistrer »).

#### Scenario: Personne sans nom
- **WHEN** l'annuaire est ouvert depuis une copie dont une personne n'a pas de `nom`, que l'on modifie `Dupont`, puis que l'on enregistre
- **THEN** `personnes.json` est réécrit sans boîte de confirmation, la personne sans nom n'a toujours pas de clé `nom`, et la validation la signale toujours
