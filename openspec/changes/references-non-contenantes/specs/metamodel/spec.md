## ADDED Requirements

### Requirement: Références non contenantes
Une référence SHALL déclarer si elle contient ses objets (`containment`, `true` par défaut). Une référence de `containment` à `false` désigne des objets de sa classe cible, ou de ses sous-classes, sans les contenir ; elle peut être simple ou multiple. La classe cible d'une référence non contenante MUST avoir un attribut identifiant (`identifier`), hérités compris, au plus un, stocké comme un texte (`String` ou type de données dérivé de `String`). Sinon, la compilation échoue avec une erreur qui cite la classe, la référence et sa classe cible. La clé `refersTo` d'un attribut, du format 0.2, est inconnue.

#### Scenario: Référence non contenante
- **WHEN** un modèle déclare dans la classe `Attribute` la référence `{ "name": "type", "type": "Type", "lowerBound": 1, "containment": false }`, et que `Type` a l'attribut identifiant `name` de type `Identifier`, dérivé de `String`
- **THEN** le modèle compilé indique que `type` n'est pas une référence de contenance, et que sa classe cible est `Type`

#### Scenario: Contenance par défaut
- **WHEN** le système lit `examples/annuaire/annuaire.model.json`, dont aucune référence ne déclare `containment`
- **THEN** les références `annuaire` et `personnes` sont des références de contenance

#### Scenario: Cible sans identifiant
- **WHEN** un modèle déclare une référence non contenante vers la classe `Mesure`, qui n'a pas d'attribut identifiant
- **THEN** la compilation échoue avec une erreur qui cite la référence et la classe `Mesure`

#### Scenario: Identifiant qui n'est pas un texte
- **WHEN** la classe cible d'une référence non contenante a pour attribut identifiant `numero`, de type `Int`
- **THEN** la compilation échoue avec une erreur qui cite `numero` et la classe cible

#### Scenario: Clé `refersTo`
- **WHEN** un attribut d'un fichier de modèle déclare `"refersTo": "Class"`
- **THEN** la lecture échoue avec une erreur qui cite la clé `refersTo`

## MODIFIED Requirements

### Requirement: Lecture des fichiers de modèle
Le système SHALL lire un modèle depuis un ou plusieurs fichiers `*.model.json` au format 0.3 : packages, éventuellement imbriqués, contenant des classes, des énumérés et des types de données. Une classe déclare ses attributs (`attributes`) et ses références (`references`), de contenance ou non (voir « Références non contenantes »). Un fichier mal formé, ou qui contient une clé inconnue, MUST être refusé avec une erreur qui le dit.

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
La valeur de `formatVersion` d'un fichier de modèle MUST être `0.3`. Une autre version MUST être refusée, avec une erreur qui cite le fichier, la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Version inconnue
- **WHEN** un fichier de modèle déclare `"formatVersion": "0.2"`
- **THEN** la lecture échoue avec une erreur qui cite le fichier, `0.2` et `0.3`

### Requirement: Métamodèle décrit avec lui-même
Le fichier `examples/model-editor/metamodel.model.json` SHALL décrire le format des fichiers de modèle avec ce même format, et se compiler. Sa racine est la classe `Model`. Il MUST accepter exactement ce que le format accepte : chaque clé d'un fichier de modèle y est un attribut ou une référence de la classe de l'objet, obligatoire là où la clé l'est. Une clé dont la valeur désigne un autre objet du modèle par son nom (super-classe, type d'un attribut ou d'une référence, type de base d'un type de donnée) y est une référence non contenante. Le fichier `examples/model-editor/editor.model.json`, propre à l'éditeur, SHALL déclarer, en plus, les classes qui ne décrivent aucun fichier de modèle : la racine de l'éditeur, `Workspace`, et le type de base, `BaseType`.

#### Scenario: Compilation du métamodèle
- **WHEN** le système compile `examples/model-editor/metamodel.model.json`
- **THEN** la compilation réussit, et le modèle contient les classes `Model`, `Package`, `Class`, `Feature`, `Attribute`, `Reference`, `Type`, `DataType`, `Enum`, `EnumLiteral` et `Constraint`, dont `Feature` et `Type` abstraites

#### Scenario: Littéraux contenus par leur énuméré
- **WHEN** on examine la classe `Enum` du métamodèle compilé
- **THEN** elle hérite de `Type`, non de `DataType`, et sa référence de contenance multiple `literals` a pour type `EnumLiteral`, dont l'attribut obligatoire `name` est un `Identifier`

#### Scenario: Références par nom
- **WHEN** on examine le métamodèle compilé
- **THEN** `Class.superClass` est une référence non contenante simple vers `Class`, `Attribute.type` une référence non contenante obligatoire vers `Type`, `Reference.type` une référence non contenante obligatoire vers `Class`, `DataType.baseType` une référence non contenante obligatoire vers `Type`, `Reference` a l'attribut booléen `containment`, et `Attribute` n'a plus d'attribut `refersTo`

#### Scenario: Classes de l'éditeur
- **WHEN** le système compile `metamodel.model.json` et `editor.model.json` ensemble
- **THEN** la compilation réussit ; `Workspace` a la référence de contenance simple `model` vers `Model` et la référence de contenance simple `baseTypes` vers `BaseTypes`, qui a la référence de contenance multiple `types` vers `BaseType` ; `BaseType` hérite de `Type`

### Requirement: Fichiers de modèle lus comme des données
Un fichier de modèle valide SHALL pouvoir être lu comme les données d'une application dont le modèle est le métamodèle avec les classes de l'éditeur, de racine `Workspace`, avec une source de cible `/model` pour le fichier et la source des types de base, `examples/model-editor/base-types.json`, de cible `/baseTypes/types`. Il MUST s'ouvrir sans diagnostic : chaque nom de classe, de type de base, de type de donnée ou d'énuméré qu'il cite est résolu. Enregistré, puis relu, il MUST donner les mêmes objets, des mêmes classes, avec les mêmes valeurs et les mêmes cibles de références, dans le même ordre ; le modèle compilé depuis le fichier réécrit MUST être le même que depuis l'original. Une seconde écriture MUST donner exactement les mêmes octets que la première.

#### Scenario: Modèle de l'annuaire en données
- **WHEN** une copie de `examples/annuaire/annuaire.model.json` est ouverte comme source de cible `/model` d'une telle application
- **THEN** l'ouverture réussit sans erreur ni diagnostic, et l'objet `Model` contient un package dont les classes `Racine`, `Annuaire` et `Personne` sont des objets `Class`, dont l'énuméré `SituationFamiliale` contient ses littéraux comme des objets `EnumLiteral`, et dont la référence `personnes` d'`Annuaire` désigne l'objet `Class` nommé `Personne`

#### Scenario: Aller-retour des trois exemples
- **WHEN** des copies de `annuaire.model.json`, `reseau.model.json` et `metamodel.model.json` sont chacune ouvertes comme données de cette application, écrites comme l'enregistrement écrit une source, et relues
- **THEN** chaque fichier relu donne les mêmes objets, classes, valeurs et cibles de références, dans le même ordre, que l'original, et le modèle compilé depuis chaque fichier réécrit est le même que celui compilé depuis l'original

#### Scenario: Écriture stable
- **WHEN** un fichier de modèle réécrit par Ortelia est relu puis enregistré une seconde fois
- **THEN** le second fichier est identique au premier, octet pour octet
