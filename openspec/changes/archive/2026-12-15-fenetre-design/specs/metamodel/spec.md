## MODIFIED Requirements

### Requirement: Métamodèle décrit avec lui-même
Le fichier `crates/ortelia-model/builtin/metamodel.model.json` SHALL décrire le format des fichiers de modèle avec ce même format, et se compiler. Sa racine est la classe `Model`. Il MUST accepter exactement ce que le format accepte : chaque clé d'un fichier de modèle y est un attribut ou une référence de la classe de l'objet, obligatoire là où la clé l'est. Une clé dont la valeur désigne un autre objet du modèle par son nom (super-classe, type d'un attribut ou d'une référence, type de base d'un type de donnée) y est une référence non contenante. Il SHALL déclarer aussi la classe `BaseType`, qui hérite de `Type` et ne décrit aucune clé d'un fichier de modèle : un type de base, prédéfini, que le type de base d'un type de donnée désigne. Le fichier `ortelia:design/editor.model.json`, propre à l'éditeur, SHALL déclarer, en plus, les classes qui ne décrivent aucun fichier de modèle et ne servent qu'à l'éditeur : sa racine, `Workspace`, et le groupe des types de base, `BaseTypes`.

#### Scenario: Compilation du métamodèle
- **WHEN** le système compile `crates/ortelia-model/builtin/metamodel.model.json`
- **THEN** la compilation réussit, et le modèle contient les classes `Model`, `Import`, `Package`, `Class`, `Feature`, `Attribute`, `Reference`, `Type`, `DataType`, `Enum`, `EnumLiteral`, `BaseType` et `Constraint`, dont `Feature` et `Type` abstraites, et `BaseType` concrète, qui hérite de `Type`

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

### Requirement: Fichiers de modèle lus comme des données
Un fichier de modèle valide SHALL pouvoir être lu comme les données d'une application dont le modèle est le métamodèle avec les classes de l'éditeur, de racine `Workspace`, avec une source de cible `/model` pour le fichier et la source des types de base, `ortelia:design/base-types.json`, de cible `/baseTypes/types`. Il MUST s'ouvrir sans problème de validation : chaque nom de classe, de type de base, de type de donnée ou d'énuméré qu'il cite est résolu, et chaque nom respecte le motif `Identifier`. Enregistré, puis relu, il MUST donner les mêmes objets, des mêmes classes, avec les mêmes valeurs et les mêmes cibles de références, dans le même ordre ; le modèle compilé depuis le fichier réécrit MUST être le même que depuis l'original. Une seconde écriture MUST donner exactement les mêmes octets que la première.

#### Scenario: Modèle de l'annuaire en données
- **WHEN** une copie de `examples/annuaire/annuaire.model.json` est ouverte comme source de cible `/model` d'une telle application
- **THEN** l'ouverture réussit sans erreur ni problème de validation, et l'objet `Model` contient un package dont les classes `Racine`, `Annuaire` et `Personne` sont des objets `Class`, dont l'énuméré `SituationFamiliale` contient ses littéraux comme des objets `EnumLiteral`, et dont la référence `personnes` d'`Annuaire` désigne l'objet `Class` nommé `Personne`

#### Scenario: Aller-retour des trois exemples
- **WHEN** des copies de `annuaire.model.json`, `reseau.model.json` et `metamodel.model.json` sont chacune ouvertes comme données de cette application, écrites comme l'enregistrement écrit une source, et relues
- **THEN** chaque fichier relu donne les mêmes objets, classes, valeurs et cibles de références, dans le même ordre, que l'original, et le modèle compilé depuis chaque fichier réécrit est le même que celui compilé depuis l'original

#### Scenario: Écriture stable
- **WHEN** un fichier de modèle réécrit par Ortelia est relu puis enregistré une seconde fois
- **THEN** le second fichier est identique au premier, octet pour octet

### Requirement: Métamodèle intégré à Ortelia
Ortelia SHALL inclure dans l'exécutable le métamodèle (`crates/ortelia-model/builtin/metamodel.model.json`, à côté du modèle des problèmes). Un fichier de modèle l'importe par le nom réservé `ortelia:metamodel`, et une application peut le citer comme modèle racine par ce nom (voir `app-config`), sans fichier sur le disque. Les classes, énumérés et types de donnée qui en viennent SHALL être reconnus comme ceux du métamodèle intégré (voir `model-analysis`). Le métamodèle intégré MUST se compiler sans erreur ; un test le vérifie.

#### Scenario: Métamodèle intégré compilé
- **WHEN** le système compile le métamodèle intégré
- **THEN** la compilation réussit, sans erreur, et la classe `Model` du modèle compilé est reconnue comme celle du métamodèle intégré

#### Scenario: Classes de l'éditeur avec le métamodèle intégré
- **WHEN** le système charge `ortelia:design/editor.model.json`, qui importe `ortelia:metamodel`
- **THEN** le chargement réussit ; `Workspace.model` a pour type la classe `Model` du métamodèle intégré, et `BaseTypes.types` la classe `BaseType` du métamodèle intégré

#### Scenario: Classe homonyme d'un autre fichier
- **WHEN** le système charge un fichier de modèle d'une application qui n'importe pas `ortelia:metamodel` et déclare, dans le package `donnees`, une classe `Model`
- **THEN** le chargement réussit, et cette classe `Model` n'est pas reconnue comme celle du métamodèle intégré
