## MODIFIED Requirements

### Requirement: Libellé d'un champ
Le libellé d'un champ SHALL être celui de son attribut, cherché comme l'en-tête d'une colonne (voir `labels`), ou, si le champ déclare la clé d'un texte (`label`), ce texte. Si l'attribut a une unité, celle qui est affichée (voir `units`) SHALL suivre le libellé entre parenthèses, par son symbole.

#### Scenario: Libellé avec unité
- **WHEN** l'attribut `taille`, d'unité `m`, a pour libellé `Taille`
- **THEN** le libellé de son champ est `Taille (m)`

#### Scenario: Clé déclarée par le champ
- **WHEN** un champ de `nom` déclare la clé `personne-nom-usage`, de texte français `Nom d'usage`
- **THEN** le libellé du champ est `Nom d'usage`

#### Scenario: Libellé dans l'unité affichée
- **WHEN** l'attribut `mini`, d'unité `degC`, a pour libellé `Minimum`
- **THEN** le libellé de son champ est `Minimum (°C)`, et `Minimum (K)` quand les températures s'affichent en `K`
