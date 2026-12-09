## MODIFIED Requirements

### Requirement: Forme d'une contrainte
Une contrainte d'une classe (`constraints`) SHALL avoir un nom (`name`, obligatoire), une condition (`condition`, obligatoire, une condition structurée polymorphe par `_type_`), une sévérité (`severity` : `ERROR`, `WARNING` ou `INFO` ; `ERROR` sans la clé) et une clé de message (`message`, facultative). La condition dit ce que doit respecter un objet valide. Une contrainte ne désigne pas de propriété : celles qu'elle concerne se déduisent de sa condition (voir « Propriétés d'une contrainte »).

#### Scenario: Contrainte lue
- **WHEN** la classe `Feature` d'un fichier de modèle déclare la contrainte `{ "name": "bornes", "message": "contrainte.bornes", "condition": { "_type_": "CompareAttributes", "path": "lowerBound", "op": "LE", "other": "upperBound" } }`
- **THEN** le modèle compilé donne à `Feature` la contrainte `bornes`, de sévérité `ERROR`, de message `contrainte.bornes`

#### Scenario: Ancienne clé `expression`
- **WHEN** une contrainte d'un fichier de modèle a une clé `expression`
- **THEN** la lecture échoue avec une erreur qui cite `expression`

#### Scenario: Ancienne clé `feature`
- **WHEN** une contrainte d'un fichier de modèle a une clé `feature`
- **THEN** la lecture échoue avec une erreur qui cite `feature`

#### Scenario: Contrainte sans condition
- **WHEN** une contrainte d'un fichier de modèle n'a pas de clé `condition`
- **THEN** la lecture échoue avec une erreur qui cite `condition`

### Requirement: Contrainte vérifiée à la compilation
À la compilation du modèle, la condition d'une contrainte SHALL être vérifiée contre la classe qui la déclare, avec les règles des conditions de `app.json`. Une erreur MUST citer le fichier, la classe, la contrainte, l'endroit fautif de la condition et ce qui l'est.

#### Scenario: Attribut inconnu dans la condition
- **WHEN** la condition de la contrainte `bornes` de `Feature` compare `upperBond`
- **THEN** la compilation échoue avec une erreur qui cite le fichier, `Feature`, `bornes` et `upperBond`

#### Scenario: Erreur dans une condition imbriquée
- **WHEN** la condition de la contrainte `bornes` est un `Or` dont la deuxième condition compare `upperBound` à `beaucoup`
- **THEN** l'erreur cite l'endroit `condition.conditions[1]` et la valeur `beaucoup`

#### Scenario: Propriété inconnue
- **WHEN** la condition de la contrainte `bornes` de `Feature` lit le chemin `lowBound`
- **THEN** la compilation échoue avec une erreur qui cite `Feature`, `bornes` et `lowBound`

### Requirement: Problème d'une contrainte non respectée
Une contrainte dont la condition est fausse sur un objet SHALL donner un seul problème, avec la sévérité de la contrainte, sur cet objet et sur toutes les propriétés de la contrainte, ou sur l'objet seul si elle n'en a aucune. Une condition vraie ne donne aucun problème. Les problèmes des contraintes d'un objet SHALL suivre ceux des règles intégrées.

#### Scenario: Borne inférieure trop grande
- **WHEN** dans l'éditeur, la référence `personnes` d'`Annuaire` reçoit une borne inférieure de 3 et une borne supérieure de 2, et que l'on applique
- **THEN** la validation donne un seul problème `ERROR` de la contrainte `bornes` sur cette référence, sur ses propriétés `lowerBound` et `upperBound`

#### Scenario: Contrainte sans propriété
- **WHEN** une contrainte `WARNING` de `Personne` dont la condition est une `InstanceOf` sans chemin n'est pas respectée par `Dupont`
- **THEN** la validation donne un problème `WARNING` sur `Dupont`, sans propriété

#### Scenario: Contrainte respectée
- **WHEN** la référence `personnes` a une borne inférieure de 0 et une borne supérieure illimitée (-1)
- **THEN** la validation ne donne aucun problème `bornes` pour elle

## ADDED Requirements

### Requirement: Propriétés d'une contrainte
Les propriétés d'une contrainte SHALL être les premiers maillons des chemins de sa condition, à toute profondeur : propriétés de sa classe, héritées comprises, chacune une fois, dans l'ordre des propriétés de la classe. Un chemin qui traverse une référence donne cette référence. La compilation du modèle les calcule une fois. Une condition qui ne lit aucune propriété de l'objet donne une contrainte sans propriété.

#### Scenario: Propriétés de `bornes`
- **WHEN** on compile le métamodèle
- **THEN** la contrainte `bornes` de `Feature` a les propriétés `lowerBound` et `upperBound`

#### Scenario: Chemin à travers une référence
- **WHEN** on compile le métamodèle
- **THEN** la contrainte `facetteMotif` de `DataType`, qui lit `pattern` et `baseType.name`, a les propriétés `pattern` et `baseType`

#### Scenario: Propriété héritée
- **WHEN** on compile le métamodèle
- **THEN** la contrainte `identifiantObligatoire` d'`Attribute` a les propriétés `lowerBound`, héritée de `Feature`, et `identifier`

#### Scenario: Chemins de chaque genre de condition
- **WHEN** une contrainte lit `path` et `other` d'une comparaison, le chemin d'un `IsSet`, d'une `InstanceOf` et d'un `Cycle`, et l'attribut d'un `Unique`, sous des `And`, `Or` et `Not`
- **THEN** chacun de ces chemins donne son premier maillon parmi ses propriétés

#### Scenario: Condition sans chemin
- **WHEN** la condition d'une contrainte est une `InstanceOf` sans chemin
- **THEN** la contrainte n'a aucune propriété
