# conditions Specification

## Purpose

Décrire dans `app.json` des conditions sur les valeurs d'un objet sous une forme structurée, éditable par des formulaires (`Compare`, `IsSet`, `And`, `Or`, `Not`, polymorphes par `_type_`), vérifiées à l'ouverture contre la classe qui les porte et évaluées par la présentation.

## Requirements

### Requirement: Conditions structurées
Une condition SHALL être un objet polymorphe par `_type_`, de l'un de ces genres :
- `Compare` : un attribut (`path`), un opérateur (`op` : `EQ`, `NE`, `LT`, `LE`, `GT` ou `GE`) et une valeur (`value`), un texte écrit dans la forme des fichiers de données (un nombre avec un point, `true` ou `false`, une date `yyyy-MM-dd`, une date-heure RFC 3339, le nom d'un littéral) ;
- `IsSet` : un attribut (`path`) ;
- `And` et `Or` : une liste de conditions (`conditions`) ;
- `Not` : une condition (`condition`).

Une condition porte sur les objets d'une classe : celle de la présentation où elle est déclarée.

#### Scenario: Condition lue
- **WHEN** le système lit la condition `{ "_type_": "Or", "conditions": [ { "_type_": "Compare", "path": "upperBound", "op": "EQ", "value": "-1" }, { "_type_": "Compare", "path": "upperBound", "op": "GT", "value": "1" } ] }`
- **THEN** il obtient un `Or` de deux comparaisons de `upperBound`, l'une égale à `-1`, l'autre supérieure à `1`

#### Scenario: Genre inconnu
- **WHEN** une condition a pour `_type_` `Matches`
- **THEN** la lecture de `app.json` échoue avec une erreur qui cite `Matches`

### Requirement: Conditions vérifiées contre la classe
À l'ouverture, chaque condition SHALL être vérifiée contre sa classe :
- le `path` d'un `Compare` MUST désigner un attribut de la classe, hérités compris ;
- le `path` d'un `IsSet` MUST désigner un attribut ou une référence non contenante de la classe, hérités compris ;
- la valeur d'un `Compare` MUST se lire selon le type de cet attribut ;
- les opérateurs `LT`, `LE`, `GT` et `GE` MUST porter sur un entier, un décimal, une date ou une date-heure ;
- la liste d'un `And` ou d'un `Or` MUST NOT être vide.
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

### Requirement: Évaluation d'une condition
Le système SHALL évaluer une condition sur un objet de sa classe, avec ses valeurs courantes dans le document :
- `Compare` est vrai si l'attribut a une valeur et que la comparaison de cette valeur à celle de la condition est vraie ; les nombres et les dates se comparent par leur ordre, les textes, booléens et littéraux par égalité. Un attribut sans valeur rend tout `Compare` faux, `NE` compris ;
- `IsSet` est vrai si l'attribut a une valeur ; pour une référence non contenante, si elle désigne au moins un objet ou garde au moins un identifiant non résolu ;
- `And` est vrai si toutes ses conditions le sont, `Or` si l'une au moins l'est, `Not` si sa condition est fausse.

#### Scenario: Égalité d'un entier
- **WHEN** la condition `upperBound` `EQ` `-1` est évaluée sur un attribut de borne supérieure -1, puis sur un attribut de borne supérieure 1
- **THEN** elle est vraie pour le premier, fausse pour le second

#### Scenario: Ordre d'un entier
- **WHEN** la condition `upperBound` `GT` `1` est évaluée sur des attributs de bornes supérieures 5, 1 et -1
- **THEN** elle est vraie pour 5, fausse pour 1 et pour -1

#### Scenario: Ordre d'une date
- **WHEN** la condition `date_naissance` `LT` `1980-01-01` est évaluée sur des personnes nées le 1975-06-01 et le 1985-03-12
- **THEN** elle est vraie pour la première, fausse pour la seconde

#### Scenario: Valeur absente
- **WHEN** les conditions `prenom` `NE` `Anne` et `IsSet` `prenom` sont évaluées sur une personne sans prénom
- **THEN** elles sont fausses toutes les deux, et `Not` de `IsSet` `prenom` est vraie

#### Scenario: Littéral et booléen
- **WHEN** les conditions `situation` `EQ` `MARIE` et `contact_autorise` `EQ` `true` sont évaluées sur la personne `Dupont` de l'annuaire
- **THEN** elles sont vraies toutes les deux

#### Scenario: Combinaisons
- **WHEN** `Or` de `upperBound` `EQ` `-1` et de `upperBound` `GT` `1` est évalué sur des attributs de bornes -1, 3 et 1, et `And` de `IsSet` `prenom` et de `Not` de `IsSet` `notes` sur une personne avec un prénom et sans notes
- **THEN** le `Or` est vrai pour -1 et 3, faux pour 1, et le `And` est vrai

#### Scenario: Super-classe renseignée
- **WHEN** la condition `IsSet` de `superClass` est évaluée, dans l'éditeur ouvert sur une copie de `metamodel.model.json`, sur les classes `Attribute`, `Class`, et sur une classe dont la super-classe est non résolue
- **THEN** elle est vraie pour `Attribute`, fausse pour `Class`, et vraie pour la troisième
