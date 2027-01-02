# Spec Delta

## ADDED Requirements

### Requirement: Changement d'une liste de valeurs enregistré
Remplacer la liste de valeurs d'un attribut SHALL donner un seul changement de valeur, avec l'ancienne liste et la nouvelle, complètes. Donner à un attribut une liste égale à la sienne, valeur par valeur et dans le même ordre, MUST NOT rien enregistrer.

#### Scenario: Liste changée
- **WHEN** une transaction remplace les `tags` `cote`, `vent` d'une station par `cote`, `port`
- **THEN** le journal contient un seul changement pour `tags`, d'ancienne valeur `cote`, `vent` et de nouvelle valeur `cote`, `port`

#### Scenario: Liste égale
- **WHEN** une transaction donne à `tags` la liste qu'il a déjà, et ne fait rien d'autre
- **THEN** la révision et le journal sont inchangés

#### Scenario: Liste vidée
- **WHEN** une transaction donne une liste vide à `tags`, qui vaut `cote`
- **THEN** le journal contient un changement d'ancienne valeur `cote` et de nouvelle valeur absente
