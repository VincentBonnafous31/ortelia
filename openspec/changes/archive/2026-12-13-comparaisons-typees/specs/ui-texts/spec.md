# Spec Delta

## ADDED Requirements

### Requirement: Textes d'une valeur booléenne choisie dans une liste
Une valeur booléenne choisie dans une liste (voir `typed-comparisons`) SHALL être nommée par un texte d'Ortelia dans la langue courante : `vrai` et `faux` en français, `true` et `false` en anglais.

#### Scenario: Liste d'un booléen
- **WHEN** dans l'éditeur, la ligne `Comparaison` d'une contrainte de `Personne` a le chemin `contact_autorise`, et que l'on ouvre sa liste `Valeur`, puis que la langue courante passe à `en`
- **THEN** la liste propose `vrai` et `faux`, puis `true` et `false`

### Requirement: Entrée « parmi » des opérateurs
Le catalogue des textes d'Ortelia SHALL contenir `operator-among`, l'entrée de la liste des opérateurs d'une comparaison qui la change en valeur parmi : `parmi…` en français, `among…` en anglais.

#### Scenario: Entrée « parmi » en anglais
- **WHEN** la langue courante est l'anglais et que l'on ouvre la liste `Operator` d'une ligne `Comparison` de chemin `nom`
- **THEN** sa dernière entrée est `among…`
