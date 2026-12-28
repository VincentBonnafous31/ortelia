## MODIFIED Requirements

### Requirement: Valeurs écrites dans la forme lue
Chaque valeur SHALL être écrite dans une forme que la lecture accepte : un entier comme un nombre JSON entier, un décimal comme un nombre JSON qui redonne la même valeur à la relecture, un booléen comme `true` ou `false`, un texte comme une chaîne, une date comme `AAAA-MM-JJ`, une date-heure comme un instant RFC 3339 en UTC (suffixe `Z`), un littéral par son texte (son nom, s'il n'en déclare pas d'autre).

#### Scenario: Valeurs de Dupont
- **WHEN** la liste de l'annuaire est écrite sans modification
- **THEN** l'objet de `Dupont` a `"date_naissance": "1985-03-12"`, `"nombre_enfants": 2`, `"taille": 1.68`, `"contact_autorise": true`, `"situation": "MARIE"` et `"inscription": "2024-01-15T09:30:00Z"`

#### Scenario: Littéral écrit par son texte
- **WHEN** un attribut a pour valeur le littéral de nom `en_cours` et de texte `en-cours`, et que la source est écrite
- **THEN** le fichier contient `en-cours`
