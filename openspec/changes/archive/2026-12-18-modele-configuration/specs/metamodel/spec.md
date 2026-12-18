# Spec Delta

## ADDED Requirements

### Requirement: Classe aux noms qualifiés
Une classe SHALL pouvoir déclarer `qualified`, un booléen, `false` par défaut, qui vaut aussi pour ses sous-classes : le nom écrit de ses objets garde au moins l'identifiant de leur contenant (voir `qualified-names`). Une sous-classe d'une classe `qualified` MUST NOT pouvoir y revenir : sa propre clé, absente ou à `false`, est sans effet.

#### Scenario: Valeur par défaut
- **WHEN** le système lit `examples/annuaire/annuaire.model.json`, dont aucune classe ne déclare `qualified`
- **THEN** aucune classe du modèle compilé n'a des noms qualifiés

#### Scenario: Valeur héritée
- **WHEN** on compile le métamodèle, dont la classe `Feature` déclare `"qualified": true`
- **THEN** les classes `Feature`, `Attribute`, `Reference` et `EnumLiteral` ont des noms qualifiés, et la classe `Class` n'en a pas

### Requirement: Éléments de modèle du métamodèle
Le métamodèle SHALL déclarer la classe abstraite `ModelElement`, d'attribut identifiant `name`, super-classe de `Class`, `Feature` et `EnumLiteral` : les éléments qu'un libellé d'une application désigne. `Package` et `Type` MUST NOT en hériter. `Feature` et `EnumLiteral` SHALL avoir des noms qualifiés.

#### Scenario: Héritage des éléments
- **WHEN** on examine le métamodèle compilé
- **THEN** `Class`, `Attribute`, `Reference` et `EnumLiteral` sont des sous-classes de `ModelElement`, et `Package`, `Enum`, `DataType` et `BaseType` n'en sont pas

#### Scenario: Écriture des modèles inchangée
- **WHEN** `annuaire.model.json` est lu comme des données puis écrit
- **THEN** ses classes et ses littéraux n'ont pas de clé `_type_`, et `name` y est leur première clé

## MODIFIED Requirements

### Requirement: Lecture des fichiers de modèle
Le système SHALL lire un modèle depuis un fichier `*.model.json` racine au format 0.9 et les fichiers qu'il importe (voir `model-imports`) : packages, éventuellement imbriqués, contenant des classes, des énumérés et des types de données. Une classe déclare ses attributs (`attributes`), ses références (`references`), de contenance ou non (voir « Références non contenantes »), et ses contraintes (`constraints`, voir `model-constraints`). Un fichier mal formé, ou qui contient une clé inconnue, MUST être refusé avec une erreur qui le dit.

#### Scenario: Modèle de l'annuaire
- **WHEN** le système lit `examples/annuaire/annuaire.model.json`
- **THEN** le modèle compilé contient les classes `Racine`, `Annuaire` et `Personne` ; `Racine` a la référence de contenance simple `annuaire` vers `Annuaire`, `Annuaire` a la référence de contenance multiple `personnes` vers `Personne`, et `Personne` a les attributs `nom`, `prenom`, `date_naissance`, `nombre_enfants`, `taille`, `contact_autorise`, `situation`, `inscription` et `notes`, de types respectifs `String`, `String`, `Date`, `Int`, `Float`, `Boolean`, l'énuméré `SituationFamiliale`, `DateTime`, et le type dérivé `TexteLong`

#### Scenario: Modèle réparti sur deux fichiers
- **WHEN** le système lit un fichier de modèle racine qui importe un second fichier, et déclare une classe qui hérite d'une classe du second
- **THEN** le modèle compilé contient les classes des deux fichiers, et la sous-classe hérite des attributs de sa super-classe

#### Scenario: Clé inconnue dans un fichier de modèle
- **WHEN** une classe d'un fichier de modèle contient la clé `atributes` (faute de frappe)
- **THEN** la lecture échoue avec une erreur qui cite la clé `atributes`

#### Scenario: Clé `$schema` refusée
- **WHEN** un fichier de modèle commence par `"$schema": "../../schemas/model.schema.json"`
- **THEN** la lecture échoue avec une erreur qui cite la clé `$schema`

### Requirement: Version du format des fichiers de modèle
La valeur de `formatVersion` d'un fichier de modèle MUST être `0.9`. Une autre version MUST être refusée, avec une erreur qui cite le fichier, la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Version inconnue
- **WHEN** un fichier de modèle déclare `"formatVersion": "0.8"`
- **THEN** la lecture échoue avec une erreur qui cite le fichier, `0.8` et `0.9`

### Requirement: Métamodèle décrit avec lui-même
Le fichier `crates/ortelia-model/builtin/metamodel.model.json` SHALL décrire le format des fichiers de modèle avec ce même format, et se compiler. Sa racine est la classe `Model`. Il MUST accepter exactement ce que le format accepte : chaque clé d'un fichier de modèle y est un attribut ou une référence de la classe de l'objet, obligatoire là où la clé l'est. Une clé dont la valeur désigne un autre objet du modèle par son nom (super-classe, type d'un attribut ou d'une référence, type de base d'un type de donnée) y est une référence non contenante. Il SHALL déclarer aussi la classe `BaseType`, qui hérite de `Type` et ne décrit aucune clé d'un fichier de modèle : un type de base, prédéfini, que le type de base d'un type de donnée désigne. Le fichier `ortelia:design/editor.model.json`, propre à l'éditeur, SHALL déclarer, en plus, les classes qui ne décrivent aucun fichier de modèle et ne servent qu'à l'éditeur : sa racine, `Workspace`, et le groupe des types de base, `BaseTypes`.

#### Scenario: Compilation du métamodèle
- **WHEN** le système compile `crates/ortelia-model/builtin/metamodel.model.json`
- **THEN** la compilation réussit, et le modèle contient les classes `Model`, `Import`, `Package`, `ModelElement`, `Class`, `Feature`, `Attribute`, `Reference`, `Type`, `DataType`, `Enum`, `EnumLiteral`, `BaseType` et `Constraint`, dont `ModelElement`, `Feature` et `Type` abstraites, et `BaseType` concrète, qui hérite de `Type`

#### Scenario: Imports d'un modèle
- **WHEN** on examine la classe `Model` du métamodèle compilé
- **THEN** elle a, avant `packages`, la référence de contenance multiple `imports` vers `Import`, dont l'attribut obligatoire `model` est un `String`

#### Scenario: Littéraux contenus par leur énuméré
- **WHEN** on examine la classe `Enum` du métamodèle compilé
- **THEN** elle hérite de `Type`, non de `DataType`, et sa référence de contenance multiple `literals` a pour type `EnumLiteral`, dont l'attribut obligatoire `name` est un `Identifier`

#### Scenario: Références par nom
- **WHEN** on examine le métamodèle compilé
- **THEN** `Class.superClass` est une référence non contenante simple vers `Class`, `Attribute.type` une référence non contenante obligatoire vers `Type`, `Reference.type` une référence non contenante obligatoire vers `Class`, `DataType.baseType` une référence non contenante obligatoire vers `BaseType`, `Reference` a l'attribut booléen `containment`, et `Attribute` n'a plus d'attribut `refersTo`

#### Scenario: Classes de l'éditeur
- **WHEN** le système charge `editor.model.json`, qui importe `ortelia:metamodel`
- **THEN** le chargement réussit ; `Workspace` a la référence de contenance simple `model` vers `Model` et la référence de contenance simple `baseTypes` vers `BaseTypes`, qui a la référence de contenance multiple `types` vers la classe `BaseType` du métamodèle ; `editor.model.json` ne déclare pas de classe `BaseType`
