# Spec Delta

## ADDED Requirements

### Requirement: Listes de valeurs vérifiées
Le système SHALL signaler, par un problème de sévérité `ERROR` sur l'objet et l'attribut, une liste qui a plus de valeurs que sa borne supérieure, et une liste dont deux valeurs sont égales si l'attribut déclare `unique`. Les facettes d'un type de donnée SHALL se vérifier pour chaque valeur ; une facette SHALL donner au plus un problème par objet et par attribut, quel que soit le nombre de valeurs fautives.

#### Scenario: Liste trop longue
- **WHEN** l'attribut `tags` a la borne supérieure 2, et que le fichier donne trois `tags` à une station
- **THEN** le fichier est lu, et la validation donne un problème sur cette station et `tags`, qui cite la borne 2

#### Scenario: Valeur en double
- **WHEN** `tags` déclare `unique`, et qu'une station a les `tags` `cote`, `vent`, `cote`
- **THEN** la validation donne un problème sur cette station et `tags`

#### Scenario: Doublon permis
- **WHEN** `seuils` ne déclare pas `unique`, et qu'une station a les `seuils` `1.2`, `1.2`
- **THEN** la validation ne donne aucun problème

#### Scenario: Facette de chaque valeur
- **WHEN** le type `Note` a `min` 0 et `max` 20, et que l'attribut `notes`, une liste de `Note`, vaut `12`, `21`, `25`, `-1`
- **THEN** la validation donne deux problèmes sur `notes` : l'un cite 20, l'autre 0

## MODIFIED Requirements

### Requirement: Valeur obligatoire absente
Le système SHALL signaler, par un problème de sévérité `ERROR` sur l'objet et la propriété, chaque attribut qui a moins de valeurs que sa borne inférieure, et chaque référence, contenante ou non, qui a moins d'éléments que la sienne. Une référence non résolue compte comme un élément.

#### Scenario: Personne sans nom
- **WHEN** on ouvre une copie de l'annuaire dont la deuxième personne n'a pas de `nom`
- **THEN** la validation donne exactement un problème, de sévérité `ERROR`, sur cette personne et l'attribut `nom`

#### Scenario: Personne créée
- **WHEN** dans l'annuaire, on exécute l'action `ajouter-personne`
- **THEN** après la transaction, la validation donne un problème sur la personne créée et l'attribut `nom`

#### Scenario: Référence obligatoire vide
- **WHEN** dans l'éditeur de modèles, on supprime la classe `Personne` en vidant les références
- **THEN** la validation donne un problème sur la référence `personnes` d'`Annuaire` et sa propriété `type`

#### Scenario: Liste trop courte
- **WHEN** l'attribut `sommets` a pour bornes 3 et -1, et qu'un objet a deux `sommets`
- **THEN** la validation donne un problème sur cet objet et `sommets`, qui cite la borne 3
