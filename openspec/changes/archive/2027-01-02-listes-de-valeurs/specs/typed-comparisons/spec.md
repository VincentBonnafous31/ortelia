# Spec Delta

## MODIFIED Requirements

### Requirement: Opérateurs selon le type
La liste `Opérateur` d'une ligne `Compare` ou `CompareAttributes` SHALL ne proposer que les opérateurs permis pour le type de l'attribut que désigne son chemin (voir `conditions`, « Conditions vérifiées contre la classe »), dans l'ordre de l'énuméré `CompareOp`. Pour un attribut à plusieurs valeurs, elle ne propose que `contient` dans une ligne `Compare`. Sans type, elle les propose tous. Pour une ligne `Compare` dont le type permet une valeur parmi (texte, entier, date, énuméré), la liste SHALL finir par l'entrée `parmi…` (`among…` en anglais).

#### Scenario: Opérateurs d'un entier
- **WHEN** dans l'éditeur, la ligne `Comparaison` d'une contrainte de `Personne` a le chemin `nombre_enfants`, et que l'on ouvre sa liste `Opérateur`
- **THEN** la liste propose `=`, `≠`, `<`, `≤`, `>`, `≥` et `parmi…`

#### Scenario: Opérateurs d'un énuméré
- **WHEN** dans l'éditeur, on ouvre la liste `Opérateur` d'une ligne `Comparaison` de chemin `situation`
- **THEN** la liste propose `=`, `≠` et `parmi…`

#### Scenario: Opérateurs d'une liste de valeurs
- **WHEN** dans l'éditeur, on ouvre la liste `Opérateur` d'une ligne `Comparaison` de chemin `tags`, une liste de textes, puis de chemin `seuils`, une liste de décimaux
- **THEN** la première propose `contient` et `parmi…`, la seconde `contient` seul

### Requirement: Opérateur remis à l'égalité
Quand le chemin d'une ligne `Compare` ou `CompareAttributes` change, et que son opérateur n'est pas permis pour le type du nouveau chemin, ou qu'il est absent, l'opérateur SHALL devenir `EQ` dans la même modification, ou `CONTAINS` pour un attribut à plusieurs valeurs. La valeur d'une ligne `Compare` MUST être gardée si elle se lit selon le nouveau type, et vidée sinon, dans la même modification.

#### Scenario: Texte remplacé par un entier
- **WHEN** dans l'éditeur, une ligne `Comparaison` de chemin `nom`, d'opérateur `contient` et de valeur `Du`, reçoit le chemin `nombre_enfants` choisi dans la boîte
- **THEN** son opérateur devient `=` et sa valeur est vidée

#### Scenario: Booléen remplacé par un énuméré
- **WHEN** dans l'éditeur, une ligne `Comparaison` de chemin `contact_autorise` et de valeur `faux` reçoit le chemin `situation`
- **THEN** sa valeur est vidée : la liste `Valeur` des littéraux n'a aucune entrée choisie

#### Scenario: Valeur encore lisible
- **WHEN** dans l'éditeur, une ligne `Comparaison` de chemin `nombre_enfants` et de valeur `2` reçoit le chemin `taille`
- **THEN** sa valeur reste `2`

#### Scenario: Texte remplacé par une liste
- **WHEN** dans l'éditeur, une ligne `Comparaison` de chemin `nom`, d'opérateur `=` et de valeur `vent`, reçoit le chemin `tags`, une liste de textes
- **THEN** son opérateur devient `contient`, et sa valeur reste `vent`
