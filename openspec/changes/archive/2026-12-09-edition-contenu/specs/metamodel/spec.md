## MODIFIED Requirements

### Requirement: Lecture des fichiers de modèle
Le système SHALL lire un modèle depuis un ou plusieurs fichiers `*.model.json` au format 0.6 : packages, éventuellement imbriqués, contenant des classes, des énumérés et des types de données. Une classe déclare ses attributs (`attributes`), ses références (`references`), de contenance ou non (voir « Références non contenantes »), et ses contraintes (`constraints`, voir `model-constraints`). Un fichier mal formé, ou qui contient une clé inconnue, MUST être refusé avec une erreur qui le dit.

#### Scenario: Modèle de l'annuaire
- **WHEN** le système lit `examples/annuaire/annuaire.model.json`
- **THEN** le modèle compilé contient les classes `Racine`, `Annuaire` et `Personne` ; `Racine` a la référence de contenance simple `annuaire` vers `Annuaire`, `Annuaire` a la référence de contenance multiple `personnes` vers `Personne`, et `Personne` a les attributs `nom`, `prenom`, `date_naissance`, `nombre_enfants`, `taille`, `contact_autorise`, `situation`, `inscription` et `notes`, de types respectifs `String`, `String`, `Date`, `Int`, `Float`, `Boolean`, l'énuméré `SituationFamiliale`, `DateTime`, et le type dérivé `TexteLong`

#### Scenario: Modèle réparti sur deux fichiers
- **WHEN** le système lit deux fichiers de modèle, dont le second déclare une classe qui hérite d'une classe du premier
- **THEN** le modèle compilé contient les classes des deux fichiers, et la sous-classe hérite des attributs de sa super-classe

#### Scenario: Clé inconnue dans un fichier de modèle
- **WHEN** une classe d'un fichier de modèle contient la clé `atributes` (faute de frappe)
- **THEN** la lecture échoue avec une erreur qui cite la clé `atributes`

#### Scenario: Clé `$schema` refusée
- **WHEN** un fichier de modèle commence par `"$schema": "../../schemas/model.schema.json"`
- **THEN** la lecture échoue avec une erreur qui cite la clé `$schema`


### Requirement: Version du format des fichiers de modèle
La valeur de `formatVersion` d'un fichier de modèle MUST être `0.6`. Une autre version MUST être refusée, avec une erreur qui cite le fichier, la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Version inconnue
- **WHEN** un fichier de modèle déclare `"formatVersion": "0.5"`
- **THEN** la lecture échoue avec une erreur qui cite le fichier, `0.5` et `0.6`

### Requirement: Conditions décrites par le métamodèle
Le métamodèle SHALL décrire la contrainte d'une classe et ses conditions : une classe par genre de condition, sous-classe de la classe abstraite `Condition`, avec exactement les clés du format. La classe d'une condition `InstanceOf`, qui désigne une classe par son nom, y est une référence non contenante.

#### Scenario: Contrainte et conditions
- **WHEN** on examine le métamodèle compilé
- **THEN** `Constraint` a les attributs `name` (obligatoire), `severity` (énuméré `Severity`) et `message`, sans attribut `feature`, et la référence de contenance simple obligatoire `condition` vers la classe abstraite `Condition`, dont héritent `Compare`, `IsSet`, `CompareAttributes`, `InstanceOf`, `Unique`, `Cycle`, `And`, `Or` et `Not` ; `InstanceOf.class` est une référence non contenante obligatoire vers `Class` ; `Unique` a la référence de contenance multiple `among` vers `Among`, qui a l'attribut obligatoire `reference` ; `op` est de l'énuméré `CompareOp`

### Requirement: Identifiant obligatoire
La contrainte `identifiantObligatoire` du métamodèle (classe `Attribute`, sévérité `WARNING`) SHALL signaler un attribut identifiant (`identifier` à `true`) dont la borne inférieure n'est pas 1.

#### Scenario: Identifiant facultatif
- **WHEN** un attribut a `identifier` à `true` et pas de borne inférieure
- **THEN** la contrainte `identifiantObligatoire` donne un problème `WARNING` sur cet attribut et ses propriétés `lowerBound` et `identifier`

### Requirement: Facettes selon le type de base dans les données
Les contraintes `facetteMotif` (`pattern`), `facetteLongueurMin` (`minLength`) et `facetteLongueurMax` (`maxLength`) de `DataType` (sévérité `WARNING`) SHALL signaler une facette qui a une valeur alors que le type de base n'est pas `String`. Les contraintes `facetteMin` (`min`) et `facetteMax` (`max`) SHALL signaler une facette qui a une valeur alors que le type de base n'est ni `Int` ni `Float`. Une facette sans valeur n'est jamais signalée.

#### Scenario: Motif d'un texte
- **WHEN** un type de donnée de type de base `String` a un motif et une longueur maximale
- **THEN** ces contraintes ne donnent aucun problème pour lui

#### Scenario: Motif d'un entier
- **WHEN** un type de donnée de type de base `Int` a un motif
- **THEN** la contrainte `facetteMotif` donne un problème `WARNING` sur ce type de donnée et ses propriétés `pattern` et `baseType`, et aucune autre contrainte de facette n'en donne

#### Scenario: Minimum d'une date
- **WHEN** un type de donnée de type de base `Date` a un minimum et un maximum
- **THEN** les contraintes `facetteMin` et `facetteMax` donnent chacune un problème `WARNING`, sur `min` et `baseType` et sur `max` et `baseType`

#### Scenario: Minimum d'un décimal
- **WHEN** un type de donnée de type de base `Float` a un minimum
- **THEN** la contrainte `facetteMin` ne donne aucun problème pour lui

## ADDED Requirements

### Requirement: Ordre d'une référence
Une référence SHALL déclarer si l'ordre de ses objets compte (`ordered`, `true` par défaut, comme dans Ecore). L'ordre ne change ni la lecture, ni l'écriture, ni la validation : les objets d'une référence gardent toujours leur ordre, et une référence non ordonnée est écrite dans l'ordre du document. Il dit seulement si un formulaire propose de déplacer ses objets (voir `form-contents`). Le métamodèle SHALL décrire cette clé par l'attribut booléen `ordered` de `Reference`.

#### Scenario: Ordre par défaut
- **WHEN** le système lit `examples/annuaire/annuaire.model.json`, dont aucune référence ne déclare `ordered`
- **THEN** la référence `personnes` d'`Annuaire` est ordonnée

#### Scenario: Liste non ordonnée
- **WHEN** un modèle déclare la référence `{ "name": "mots", "type": "Mot", "upperBound": -1, "ordered": false }`
- **THEN** le modèle compilé indique que `mots` n'est pas ordonnée, et un fichier de données qui en contient trois objets est relu, puis écrit, avec ces trois objets dans le même ordre

#### Scenario: Ordre dans le métamodèle
- **WHEN** on examine le métamodèle compilé
- **THEN** `Reference` a l'attribut booléen `ordered`, de valeur par défaut `true`
