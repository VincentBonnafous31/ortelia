## MODIFIED Requirements

### Requirement: Lecture des fichiers de modèle
Le système SHALL lire un modèle depuis un ou plusieurs fichiers `*.model.json` au format 0.5 : packages, éventuellement imbriqués, contenant des classes, des énumérés et des types de données. Une classe déclare ses attributs (`attributes`), ses références (`references`), de contenance ou non (voir « Références non contenantes »), et ses contraintes (`constraints`, voir `model-constraints`). Un fichier mal formé, ou qui contient une clé inconnue, MUST être refusé avec une erreur qui le dit.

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

### Requirement: Énumérés et types dérivés
Un énuméré SHALL déclarer une liste ordonnée de littéraux, chacun un objet qui porte son nom (`name`), et un attribut de ce type prend l'un de ces littéraux pour valeur. Un énuméré n'a pas de type de base : la clé `baseType` y est inconnue. Un type de données SHALL déclarer un type de base (`baseType`, obligatoire), qui MUST être l'un des types de base (`String`, `Int`, `Float`, `Boolean`, `Date`, `DateTime`), et un attribut de ce type de données SHALL être stocké comme ce type de base. Un type de base qui est un type de données, un énuméré, ou un nom inconnu MUST faire échouer la compilation, avec une erreur qui cite le type de données, le nom de son type de base et le fichier qui le déclare, même si aucun attribut n'utilise ce type de données.

#### Scenario: Littéraux d'un énuméré
- **WHEN** un modèle déclare l'énuméré `Qualite` avec les littéraux `[{ "name": "BONNE" }, { "name": "DOUTEUSE" }, { "name": "FAUSSE" }]`
- **THEN** le modèle compilé donne ces trois littéraux dans cet ordre

#### Scenario: Littéral écrit comme un texte
- **WHEN** un modèle déclare l'énuméré `Qualite` avec les littéraux `["BONNE", "DOUTEUSE"]`, la forme du format 0.1
- **THEN** la lecture échoue avec une erreur qui indique qu'un objet était attendu, avec la ligne et la colonne

#### Scenario: Énuméré avec un type de base
- **WHEN** un énuméré déclare `"baseType": "String"`
- **THEN** la lecture échoue avec une erreur qui cite la clé `baseType`

#### Scenario: Type dérivé d'un type de base
- **WHEN** un modèle déclare le type de données `Identifier` de type de base `String`, et un attribut de type `Identifier`
- **THEN** cet attribut est stocké comme un `String`

#### Scenario: Type dérivé d'un type de données
- **WHEN** un modèle déclare le type de données `Code`, de type de base `String`, et le type de données `CodeCourt`, de type de base `Code`
- **THEN** la compilation échoue avec une erreur qui cite `CodeCourt`, `Code` et le fichier du modèle

#### Scenario: Type dérivé d'un énuméré
- **WHEN** un modèle déclare l'énuméré `Qualite` et le type de données `QualiteMesuree`, de type de base `Qualite`
- **THEN** la compilation échoue avec une erreur qui cite `QualiteMesuree` et `Qualite`

#### Scenario: Type de base inconnu d'un type inutilisé
- **WHEN** un modèle déclare le type de données `Code`, de type de base `Texte`, qu'aucun attribut n'utilise
- **THEN** la compilation échoue avec une erreur qui cite `Code` et `Texte`

### Requirement: Version du format des fichiers de modèle
La valeur de `formatVersion` d'un fichier de modèle MUST être `0.5`. Une autre version MUST être refusée, avec une erreur qui cite le fichier, la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Version inconnue
- **WHEN** un fichier de modèle déclare `"formatVersion": "0.4"`
- **THEN** la lecture échoue avec une erreur qui cite le fichier, `0.4` et `0.5`

### Requirement: Métamodèle décrit avec lui-même
Le fichier `examples/model-editor/metamodel.model.json` SHALL décrire le format des fichiers de modèle avec ce même format, et se compiler. Sa racine est la classe `Model`. Il MUST accepter exactement ce que le format accepte : chaque clé d'un fichier de modèle y est un attribut ou une référence de la classe de l'objet, obligatoire là où la clé l'est. Une clé dont la valeur désigne un autre objet du modèle par son nom (super-classe, type d'un attribut ou d'une référence, type de base d'un type de donnée) y est une référence non contenante. Il SHALL déclarer aussi la classe `BaseType`, qui hérite de `Type` et ne décrit aucune clé d'un fichier de modèle : un type de base, prédéfini, que le type de base d'un type de donnée désigne. Le fichier `examples/model-editor/editor.model.json`, propre à l'éditeur, SHALL déclarer, en plus, les classes qui ne décrivent aucun fichier de modèle et ne servent qu'à l'éditeur : sa racine, `Workspace`, et le groupe des types de base, `BaseTypes`.

#### Scenario: Compilation du métamodèle
- **WHEN** le système compile `examples/model-editor/metamodel.model.json`
- **THEN** la compilation réussit, et le modèle contient les classes `Model`, `Package`, `Class`, `Feature`, `Attribute`, `Reference`, `Type`, `DataType`, `Enum`, `EnumLiteral`, `BaseType` et `Constraint`, dont `Feature` et `Type` abstraites, et `BaseType` concrète, qui hérite de `Type`

#### Scenario: Littéraux contenus par leur énuméré
- **WHEN** on examine la classe `Enum` du métamodèle compilé
- **THEN** elle hérite de `Type`, non de `DataType`, et sa référence de contenance multiple `literals` a pour type `EnumLiteral`, dont l'attribut obligatoire `name` est un `Identifier`

#### Scenario: Références par nom
- **WHEN** on examine le métamodèle compilé
- **THEN** `Class.superClass` est une référence non contenante simple vers `Class`, `Attribute.type` une référence non contenante obligatoire vers `Type`, `Reference.type` une référence non contenante obligatoire vers `Class`, `DataType.baseType` une référence non contenante obligatoire vers `BaseType`, `Reference` a l'attribut booléen `containment`, et `Attribute` n'a plus d'attribut `refersTo`

#### Scenario: Classes de l'éditeur
- **WHEN** le système compile `metamodel.model.json` et `editor.model.json` ensemble
- **THEN** la compilation réussit ; `Workspace` a la référence de contenance simple `model` vers `Model` et la référence de contenance simple `baseTypes` vers `BaseTypes`, qui a la référence de contenance multiple `types` vers la classe `BaseType` du métamodèle ; `editor.model.json` ne déclare pas de classe `BaseType`

### Requirement: Facettes des types de donnée
Le modèle compilé SHALL donner, pour chaque attribut d'un type de donnée déclaré, les facettes de ce type : motif (`pattern`), `min`, `max`, `minLength` et `maxLength`. Un attribut d'un type de base ou d'un énuméré n'a pas de facette. Un motif qui n'est pas une expression régulière valide SHALL faire échouer la compilation, avec une erreur qui cite le type de donnée et son fichier.

#### Scenario: Facette du type Identifier
- **WHEN** on compile le métamodèle, dont le type de donnée `Identifier` déclare le motif `^[A-Za-z_][A-Za-z0-9_]*$`
- **THEN** l'attribut `name` de `Class` a ce motif pour facette, et reste stocké comme un `String`

#### Scenario: Facettes d'un type de donnée
- **WHEN** le type `Code` (de type de base `String`) déclare `minLength` 2 et `maxLength` 4, et le type `Note` (de type de base `Int`) déclare `min` 0 et `max` 20
- **THEN** un attribut de type `Code` a les facettes `minLength` 2 et `maxLength` 4, et un attribut de type `Note` les facettes `min` 0 et `max` 20

#### Scenario: Facettes d'un type dérivé d'un type dérivé
- **WHEN** le type `Code` (de type de base `String`) déclare `minLength` 2, et le type `CodeCourt` (de type de base `Code`) déclare `maxLength` 3
- **THEN** la compilation échoue sur `CodeCourt` (voir « Énumérés et types dérivés ») : aucune facette n'est fusionnée le long d'une chaîne de types de donnée

#### Scenario: Attribut d'un type de base
- **WHEN** on compile le modèle de l'annuaire
- **THEN** l'attribut `nom` de `Personne`, de type `String`, n'a aucune facette

#### Scenario: Motif invalide
- **WHEN** un modèle déclare le type de donnée `Code` avec le motif `[A-Z`
- **THEN** la compilation échoue avec une erreur qui cite `Code`
