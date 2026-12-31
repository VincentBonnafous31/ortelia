## MODIFIED Requirements

### Requirement: Nombres
Un entier SHALL s'afficher en chiffres, sans séparateur de milliers, précédé de `-` s'il est négatif. Un décimal SHALL s'afficher avec le moins de chiffres qui le représente exactement, sans exposant, avec pour séparateur décimal la virgule en français et le point en anglais. Un nombre converti dans une autre unité (voir `units`), entier ou décimal, SHALL s'afficher comme un décimal arrondi à six chiffres significatifs, sans que sa partie entière soit arrondie à moins que l'unité.

#### Scenario: Taille en français
- **WHEN** la langue courante est `fr` et que la taille vaut 1.68
- **THEN** la cellule affiche `1,68`

#### Scenario: Taille en anglais
- **WHEN** la langue courante est `en` et que la taille vaut 1.68
- **THEN** la cellule affiche `1.68`

#### Scenario: Grand entier
- **WHEN** un entier vaut 1234567
- **THEN** la cellule affiche `1234567`

#### Scenario: Nombre converti
- **WHEN** un angle de 45 `deg` s'affiche en `rad`, et une distance de 1234567,8 `m` en `cm`
- **THEN** les cellules affichent `0,785398` et `123456780`

#### Scenario: Zéro converti
- **WHEN** une température de 273,15 `K` s'affiche en `degC`
- **THEN** la cellule affiche `0`
