## MODIFIED Requirements

### Requirement: Conversion des valeurs texte
Une valeur fournie sous forme de texte SHALL être convertie selon le type de l'attribut : nombre pour `Int` et `Float`, `true` ou `false` pour `Boolean`, date ISO 8601 pour `Date`, instant RFC 3339 avec décalage pour `DateTime`, texte d'un littéral pour un énuméré (son nom, s'il n'en déclare pas d'autre). Un texte non convertible MUST être refusé, comme une date-heure plus précise que la microseconde.

#### Scenario: Conversions réussies
- **WHEN** l'API de construction reçoit les textes `42` pour un `Int`, `12.5` pour un `Float`, `true` pour un `Boolean`, `1985-03-12` pour une `Date`, `2026-03-12T10:15:00.123456Z` pour une `DateTime` et `ORANGE` pour l'énuméré `NiveauAlerte`
- **THEN** les attributs valent respectivement 42, 12,5, vrai, le 12 mars 1985, l'instant 10:15:00,123456 UTC du 12 mars 2026, et le littéral `ORANGE`

#### Scenario: Texte non convertible
- **WHEN** l'API de construction reçoit le texte `1985-13-45` pour un attribut `Date`
- **THEN** la construction échoue avec une erreur de type de valeur

#### Scenario: Date-heure trop précise
- **WHEN** l'API de construction reçoit `2026-03-12T10:15:00.123456789Z` pour un attribut `DateTime`
- **THEN** la construction échoue avec une erreur de type de valeur, au lieu de tronquer l'instant

#### Scenario: Date-heure sans décalage
- **WHEN** l'API de construction reçoit `2026-03-12T10:15:00` pour un attribut `DateTime`
- **THEN** la construction échoue avec une erreur de type de valeur

#### Scenario: Littéral lu par son texte
- **WHEN** un fichier donne `en-cours`, puis `en_cours`, à un attribut dont l'énuméré a le littéral de nom `en_cours` et de texte `en-cours`
- **THEN** la première valeur est ce littéral, et la seconde est refusée avec une erreur de type de valeur
