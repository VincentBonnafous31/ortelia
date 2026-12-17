## MODIFIED Requirements

### Requirement: Classe concrète donnée par `_type_`
La clé réservée `_type_` SHALL donner le nom de la classe concrète d'un objet, à n'importe quelle position parmi ses clés, résolu par la règle des noms qualifiés (voir `qualified-names`) parmi les classes du modèle. Sans `_type_`, l'objet prend le type déclaré de sa référence. Une classe inconnue, ambiguë, abstraite, ou qui n'est ni le type déclaré ni l'une de ses sous-classes MUST être refusée.

#### Scenario: `_type_` après d'autres clés
- **WHEN** un objet de la liste `equipements` s'écrit `{ "numero_serie": "T-17", "_type_": "Thermometre", "plage_min": -40 }`
- **THEN** il est chargé comme un `Thermometre`, avec les mêmes valeurs que si `_type_` avait été la première clé

#### Scenario: `_type_` absent avec un type déclaré concret
- **WHEN** un objet de la liste `coins` d'une maille n'a pas de clé `_type_`
- **THEN** il est chargé comme un `Point`, type déclaré de `coins`

#### Scenario: `_type_` absent avec un type déclaré abstrait
- **WHEN** un objet de la liste `equipements` n'a pas de clé `_type_`
- **THEN** le chargement est refusé, car `Equipement` est abstraite

#### Scenario: Classe non conforme
- **WHEN** un objet de la liste `equipements` a pour `_type_` la valeur `Releve`
- **THEN** le chargement est refusé avec une erreur qui cite `Releve` et `Equipement`

#### Scenario: `_type_` qualifié
- **WHEN** le modèle a les classes `a.Capteur` et `b.Capteur`, toutes deux sous-classes du type déclaré, et qu'un objet a pour `_type_` la valeur `b.Capteur`
- **THEN** il est chargé comme la classe `Capteur` du package `b`

#### Scenario: `_type_` ambigu
- **WHEN** le modèle a les classes `a.Capteur` et `b.Capteur`, et qu'un objet a pour `_type_` la valeur `Capteur`
- **THEN** le chargement est refusé avec une erreur qui cite `Capteur`, `a.Capteur` et `b.Capteur`
