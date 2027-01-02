# Spec Delta

## ADDED Requirements

### Requirement: Condition sur une liste de valeurs
Un attribut à plusieurs valeurs SHALL être permis dans trois conditions :
- `IsSet`, vraie si la liste a au moins une valeur ;
- `Compare` d'opérateur `CONTAINS`, pour tout type, vraie si l'une de ses valeurs est égale à celle de la condition, qui se lit selon le type de l'attribut ;
- `In`, pour les types qu'elle permet, vraie si l'une de ses valeurs est dans la liste de la condition.

Tout autre opérateur, et toute autre condition qui lit une valeur (`CompareAttributes`, `Unique`), MUST faire échouer la vérification, avec une erreur qui cite l'attribut et l'opérateur ou la condition. Ces règles valent pour `app.json` comme pour les contraintes d'un modèle.

#### Scenario: Contient une valeur
- **WHEN** la condition `tags` `CONTAINS` `vent` est évaluée sur des stations de `tags` `cote`, `vent`, puis `ventilateur`, puis sans `tags`
- **THEN** elle est vraie pour la première, fausse pour les deux autres

#### Scenario: Contient un nombre
- **WHEN** la condition `seuils` `CONTAINS` `2` est évaluée sur une station de `seuils` `1.5`, `2`
- **THEN** la vérification réussit, et la condition est vraie

#### Scenario: Une valeur parmi
- **WHEN** la condition `{ "_type_": "In", "path": "niveaux", "values": [{ "value": "ORANGE" }, { "value": "ROUGE" }] }` est évaluée sur des stations de `niveaux` `JAUNE`, `ORANGE`, puis `JAUNE`
- **THEN** elle est vraie pour la première, fausse pour la seconde

#### Scenario: Liste renseignée
- **WHEN** la condition `IsSet` de `tags` est évaluée sur une station dont le fichier donne `"tags": []`
- **THEN** elle est fausse

#### Scenario: Égalité refusée
- **WHEN** une condition de la présentation de `Station` compare `tags` par `EQ` à `vent`
- **THEN** la vérification échoue avec une erreur qui cite `EQ` et `tags`

#### Scenario: Comparaison de deux attributs
- **WHEN** une contrainte de `Station` compare `seuils` et `altitude` par `CompareAttributes`
- **THEN** la compilation du modèle échoue avec une erreur qui cite `seuils`

## MODIFIED Requirements

### Requirement: Conditions vérifiées contre la classe
À l'ouverture, chaque condition SHALL être vérifiée contre sa classe :
- le `path` d'un `Compare` ou d'un `In` MUST désigner un attribut de la classe, hérités compris ;
- le `path` d'un `IsSet` MUST désigner un attribut ou une référence non contenante de la classe, hérités compris ;
- la valeur d'un `Compare`, et chaque valeur d'un `In`, MUST se lire selon le type de cet attribut ;
- l'opérateur MUST être permis pour le type de l'attribut, un type de donnée valant son type de base : `EQ` pour tout type ; `NE` pour tout type sauf un booléen ; `LT`, `LE`, `GT` et `GE` pour un entier, un décimal, une date ou une date-heure ; `CONTAINS` et `STARTS_WITH` pour un texte ; un attribut à plusieurs valeurs a ses propres règles (voir « Condition sur une liste de valeurs ») ;
- l'attribut d'un `In` MUST être un texte, un entier, une date ou un énuméré ;
- la liste d'un `And`, d'un `Or` ou d'un `In` MUST NOT être vide.
Une erreur cite la classe et ce qui est fautif.

#### Scenario: Attribut inconnu
- **WHEN** une condition de la présentation de `Feature` compare `upperBond`
- **THEN** la vérification échoue avec une erreur qui cite `upperBond` et `Feature`

#### Scenario: Valeur illisible
- **WHEN** une condition de la présentation de `Feature` compare `upperBound` à `beaucoup`
- **THEN** la vérification échoue avec une erreur qui cite `beaucoup` et `upperBound`

#### Scenario: Ordre sur un texte
- **WHEN** une condition de la présentation de `Personne` de l'annuaire compare `nom` par `LT` à `M`
- **THEN** la vérification échoue avec une erreur qui cite `LT` et `nom`

#### Scenario: Littéral d'un énuméré
- **WHEN** une condition de la présentation de `Personne` de l'annuaire compare `situation` par `EQ` à `MARIE`
- **THEN** la vérification réussit

#### Scenario: Liste vide
- **WHEN** une condition est `{ "_type_": "And", "conditions": [] }`
- **THEN** la vérification échoue avec une erreur qui cite `And`

#### Scenario: Référence renseignée
- **WHEN** une condition de la présentation de `Class` du métamodèle est `{ "_type_": "IsSet", "path": "superClass" }`
- **THEN** la vérification réussit

#### Scenario: Erreur située dans la condition
- **WHEN** la deuxième condition d'un `Or` de la règle d'icône `rules[0]` de la présentation de `Feature` compare `upperBond`
- **THEN** l'erreur cite `Feature`, `upperBond` et l'endroit `icon.rules[0].when.conditions[1]`

#### Scenario: Contient sur un entier
- **WHEN** une condition de la présentation de `Personne` de l'annuaire compare `nombre_enfants` par `CONTAINS` à `2`
- **THEN** la vérification échoue avec une erreur qui cite `CONTAINS` et `nombre_enfants`

#### Scenario: Différent d'un booléen
- **WHEN** une condition de la présentation de `Personne` de l'annuaire compare `contact_autorise` par `NE` à `true`
- **THEN** la vérification échoue avec une erreur qui cite `NE` et `contact_autorise`

#### Scenario: Différent d'un littéral
- **WHEN** une condition de la présentation de `Personne` de l'annuaire compare `situation` par `NE` à `MARIE`, puis une autre par `LT` à `MARIE`
- **THEN** la première vérification réussit, la seconde échoue avec une erreur qui cite `LT` et `situation`

#### Scenario: Contient sur un type de donnée texte
- **WHEN** une condition de la présentation de `Personne` de l'annuaire compare `notes` (type de donnée `TexteLong`, de type de base `String`) par `CONTAINS` à `urgent`
- **THEN** la vérification réussit

#### Scenario: Valeur parmi des décimaux
- **WHEN** une condition de la présentation de `Personne` de l'annuaire est `{ "_type_": "In", "path": "taille", "values": [{ "value": "1.80" }] }`
- **THEN** la vérification échoue avec une erreur qui cite `In` et `taille`

#### Scenario: Valeur illisible dans une liste
- **WHEN** une condition de la présentation de `Personne` de l'annuaire est `{ "_type_": "In", "path": "nombre_enfants", "values": [{ "value": "1" }, { "value": "deux" }] }`
- **THEN** la vérification échoue avec une erreur qui cite `deux` et `nombre_enfants`, située dans la seconde valeur

#### Scenario: Valeur parmi une liste vide
- **WHEN** une condition est `{ "_type_": "In", "path": "situation", "values": [] }`
- **THEN** la vérification échoue avec une erreur qui cite `In`
