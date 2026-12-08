## MODIFIED Requirements

### Requirement: Conditions structurées
Une condition SHALL être un objet polymorphe par `_type_`, de l'un de ces genres :
- `Compare` : un attribut (`path`), un opérateur (`op` : `EQ`, `NE`, `LT`, `LE`, `GT` ou `GE`) et une valeur (`value`), un texte écrit dans la forme des fichiers de données (un nombre avec un point, `true` ou `false`, une date `yyyy-MM-dd`, une date-heure RFC 3339, le nom d'un littéral) ;
- `IsSet` : un attribut ou une référence non contenante (`path`) ;
- `CompareAttributes` : deux attributs (`path` et `other`) et un opérateur (`op`) ;
- `InstanceOf` : une classe (`class`) et, en option, une référence (`path`) ;
- `Unique` : un attribut (`path`) et, en option, des références de voisinage (`among`), chacune un objet qui nomme une référence (`reference`) ;
- `Cycle` : une référence (`path`) ;
- `And` et `Or` : une liste de conditions (`conditions`) ;
- `Not` : une condition (`condition`).

Une condition porte sur les objets d'une classe : celle de la présentation où elle est déclarée dans `app.json`, ou celle de la contrainte d'un fichier de modèle qui la porte.

#### Scenario: Condition lue
- **WHEN** le système lit la condition `{ "_type_": "Or", "conditions": [ { "_type_": "Compare", "path": "upperBound", "op": "EQ", "value": "-1" }, { "_type_": "Compare", "path": "upperBound", "op": "GT", "value": "1" } ] }`
- **THEN** il obtient un `Or` de deux comparaisons de `upperBound`, l'une égale à `-1`, l'autre supérieure à `1`

#### Scenario: Nouveaux genres lus
- **WHEN** le système lit les conditions `{ "_type_": "CompareAttributes", "path": "lowerBound", "op": "LE", "other": "upperBound" }`, `{ "_type_": "InstanceOf", "path": "type", "class": "Enum" }`, `{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }, { "reference": "enums" }, { "reference": "dataTypes" }] }` et `{ "_type_": "Cycle", "path": "superClass" }`
- **THEN** il obtient une comparaison de deux attributs, un test de classe, un test d'unicité parmi trois références et un test de cycle

#### Scenario: Genre inconnu
- **WHEN** une condition a pour `_type_` `Matches`
- **THEN** la lecture de `app.json` échoue avec une erreur qui cite `Matches`

#### Scenario: Ancienne forme de `among`
- **WHEN** une condition `Unique` de `app.json` a pour `among` la liste de textes `["classes", "enums"]`
- **THEN** la lecture échoue

#### Scenario: Condition d'une contrainte
- **WHEN** la contrainte `cycleHeritage` de la classe `Class` d'un fichier de modèle a pour condition `{ "_type_": "Not", "condition": { "_type_": "Cycle", "path": "superClass" } }`
- **THEN** la condition est lue et vérifiée contre la classe `Class`

### Requirement: Unicité parmi les voisins
Une condition `Unique` SHALL être vraie si aucun voisin de l'objet n'a la même valeur que lui pour l'attribut `path`. Les voisins sont les autres objets contenus par le conteneur de l'objet dans les références nommées par les objets de `among`, ou, sans `among`, dans la référence qui contient l'objet. Un voisin compare l'attribut de même nom de sa classe ; un voisin qui n'en a pas, ou une valeur absente, ne compte pas. Un objet sans conteneur n'a aucun voisin.

#### Scenario: Nom unique dans un package
- **WHEN** la condition `{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }, { "reference": "enums" }, { "reference": "dataTypes" }] }` est évaluée sur une classe `Personne` et sur un énuméré `Personne` du même package, puis sur la classe `Annuaire` de ce package
- **THEN** elle est fausse pour la classe et l'énuméré `Personne`, vraie pour `Annuaire`

#### Scenario: Voisins de la même liste
- **WHEN** la condition `{ "_type_": "Unique", "path": "name" }` est évaluée sur deux littéraux `MARIE` d'un même énuméré
- **THEN** elle est fausse pour les deux

#### Scenario: Valeur absente
- **WHEN** la condition `{ "_type_": "Unique", "path": "name" }` est évaluée sur deux littéraux sans nom d'un même énuméré
- **THEN** elle est vraie pour les deux

#### Scenario: Référence de voisinage inconnue
- **WHEN** une condition de la présentation de `Class` est `{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }, { "reference": "types" }] }`
- **THEN** la vérification échoue avec une erreur qui cite `types`
