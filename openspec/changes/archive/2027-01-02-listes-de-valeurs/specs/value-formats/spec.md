# Spec Delta

## ADDED Requirements

### Requirement: Liste de valeurs
Les valeurs d'une liste SHALL s'afficher dans leur ordre, chacune avec le texte d'une valeur seule (format, libellé d'un littéral, texte d'une valeur décrite, `vrai` ou `faux` pour un booléen), séparées par `, `, ou par `; ` pour des décimaux. L'unité que la cellule montre après un nombre n'est écrite qu'une fois, après la dernière valeur. Une cellule, un champ ou un libellé SHALL montrer au plus cent valeurs, puis `…`. Une liste SHALL être alignée à gauche, sauf alignement déclaré.

#### Scenario: Textes
- **WHEN** `tags` a les valeurs `cote` et `vent`
- **THEN** sa cellule affiche `cote, vent`, alignée à gauche

#### Scenario: Décimaux en français
- **WHEN** `seuils` a les valeurs 1,5 et 2,25, et que la langue courante est `fr`
- **THEN** sa cellule affiche `1,5; 2,25`

#### Scenario: Littéraux
- **WHEN** `niveaux` a les valeurs `JAUNE` et `ORANGE`, de libellés français `Jaune` et `Orange`
- **THEN** sa cellule affiche `Jaune, Orange`

#### Scenario: Longue liste
- **WHEN** un attribut a 150 valeurs
- **THEN** sa cellule en affiche cent, puis `…`
