# metamodel Specification

## Purpose

Décrire les données d'une application par un modèle lu à l'exécution (packages, classes, attributs, contenance, énumérés, types de données), et le compiler sous une forme où chaque attribut a une position fixe et chaque nom est résolu une seule fois.

## Requirements

### Requirement: Lecture des fichiers de modèle
Le système SHALL lire un modèle depuis un fichier `*.model.json` racine au format 0.10 et les fichiers qu'il importe (voir `model-imports`) : packages, éventuellement imbriqués, contenant des classes, des énumérés et des types de données. Une classe déclare ses attributs (`attributes`), ses références (`references`), de contenance ou non (voir « Références non contenantes »), et ses contraintes (`constraints`, voir `model-constraints`). Un fichier mal formé, ou qui contient une clé inconnue, MUST être refusé avec une erreur qui le dit.

#### Scenario: Modèle de l'annuaire
- **WHEN** le système lit `test-data/annuaire/annuaire.model.json`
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

### Requirement: Types de base
Le métamodèle SHALL fournir les types de base `String`, `Int` (entier signé de 64 bits), `Float` (flottant de 64 bits), `Boolean`, `Date` (date civile, sans heure ni fuseau) et `DateTime` (instant UTC, à la microseconde). Ces noms sont disponibles dans tout modèle sans déclaration.

#### Scenario: Attribut d'un type de base
- **WHEN** un modèle déclare l'attribut `altitude` de type `Int` dans la classe `Station`
- **THEN** le modèle compilé donne `Int` comme type de cet attribut

#### Scenario: Type inconnu
- **WHEN** un attribut est déclaré avec le type `Entier`, qui n'est ni un type de base, ni un énuméré, ni un type de données du modèle
- **THEN** la compilation échoue avec une erreur qui cite le type `Entier` et l'attribut concerné

### Requirement: Énumérés et types dérivés
Un énuméré SHALL déclarer une liste ordonnée de littéraux, chacun un objet qui porte son nom (`name`) et, s'il diffère de ce nom, son texte dans les fichiers de données (`literal`), et un attribut de ce type prend l'un de ces littéraux pour valeur. Partout ailleurs que dans un fichier de données (valeur par défaut, condition, libellé), un littéral SHALL se désigner par son nom. Un énuméré n'a pas de type de base : la clé `baseType` y est inconnue. Un type de données SHALL déclarer un type de base (`baseType`, obligatoire), qui MUST être l'un des types de base (`String`, `Int`, `Float`, `Boolean`, `Date`, `DateTime`), et un attribut de ce type de données SHALL être stocké comme ce type de base. Un type de base qui est un type de données, un énuméré, ou un nom inconnu MUST faire échouer la compilation, avec une erreur qui cite le type de données, le nom de son type de base et le fichier qui le déclare, même si aucun attribut n'utilise ce type de données.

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

#### Scenario: Texte d'un littéral
- **WHEN** un modèle déclare le littéral `{ "name": "en_cours", "literal": "en-cours" }`, et la valeur par défaut `en_cours` d'un attribut de cet énuméré
- **THEN** la compilation réussit, et le modèle compilé donne à ce littéral le nom `en_cours` et le texte `en-cours`

### Requirement: Héritage simple
Une classe SHALL pouvoir déclarer une super-classe (`superClass`) au plus ; elle hérite alors de tous les attributs et de toutes les références de ses ancêtres. Une classe déclarée abstraite (`abstract`) MUST NOT être instanciable. Une super-classe introuvable ou un cycle d'héritage MUST faire échouer la compilation.

#### Scenario: Héritage sur trois niveaux
- **WHEN** `Thermometre` hérite de `Capteur`, qui hérite de `Equipement`
- **THEN** `Thermometre` a les attributs de `Equipement`, puis ceux de `Capteur`, puis les siens, et sa référence `mesures` déclarée dans `Capteur`

#### Scenario: Super-classe introuvable
- **WHEN** une classe déclare la super-classe `Equipment`, absente du modèle
- **THEN** la compilation échoue avec une erreur qui cite `Equipment`

#### Scenario: Cycle d'héritage
- **WHEN** la classe `A` hérite de `B` et la classe `B` hérite de `A`
- **THEN** la compilation échoue avec une erreur qui cite le cycle

### Requirement: Position fixe des attributs
Chaque attribut et chaque référence de contenance SHALL recevoir une position fixe dans sa classe. Cette position MUST être la même dans toutes les sous-classes. Les attributs hérités viennent d'abord, dans l'ordre de leurs ancêtres.

#### Scenario: Attribut hérité dans deux sous-classes
- **WHEN** l'attribut `numero_serie` est déclaré dans `Equipement`, dont héritent `Thermometre` et `Camera`
- **THEN** l'identifiant de `numero_serie` obtenu depuis `Thermometre` est le même que celui obtenu depuis `Camera`

### Requirement: Résolution des noms
Le système SHALL résoudre une seule fois un nom de classe, d'attribut ou de référence en un identifiant, utilisé ensuite pour tous les accès. Un attribut hérité MUST se trouver par son nom depuis une sous-classe. Une super-classe, le type d'un attribut ou d'une référence et le type de base d'un type de donnée SHALL se résoudre par la règle des noms qualifiés (voir `qualified-names`), dans le périmètre du fichier qui les déclare (voir `model-imports`), les classes d'un côté, les types de base, énumérés et types de donnée de l'autre. Un nom ambigu MUST faire échouer la compilation. Deux classes, ou deux types, de même nom complet, ou deux attributs ou références du même nom dans une classe et ses ancêtres, MUST faire échouer la compilation.

#### Scenario: Attribut hérité trouvé depuis la sous-classe
- **WHEN** on recherche l'attribut `instant` dans la classe `Releve`, qui hérite de `Mesure` où il est déclaré
- **THEN** la recherche donne l'identifiant de `instant`

#### Scenario: Nom inconnu
- **WHEN** on recherche l'attribut `temperature` dans la classe `Releve`
- **THEN** la recherche ne donne aucun identifiant

#### Scenario: Classes de même nom dans deux packages
- **WHEN** les packages `geo` et `dessin` déclarent chacun une classe `Point`, et que les références qui les désignent écrivent `geo.Point` et `dessin.Point`
- **THEN** la compilation réussit, et chaque référence a pour classe cible la classe `Point` de son package

#### Scenario: Nom ambigu
- **WHEN** les packages `geo` et `dessin` déclarent chacun une classe `Point`, et qu'une référence a pour type `Point`
- **THEN** la compilation échoue avec une erreur située sur le type de la référence, qui cite `Point`, `geo.Point` et `dessin.Point`

#### Scenario: Classe en double
- **WHEN** le package `geo` déclare deux classes `Point`
- **THEN** la compilation échoue avec une erreur qui cite `Point`

#### Scenario: Type de donnée nommé comme un type de base
- **WHEN** le package `annuaire` déclare un type de donnée `String`, et qu'un attribut a pour type `String`
- **THEN** la compilation réussit, et l'attribut a pour type le type de base `String` ; un attribut de type `annuaire.String` a pour type le type de donnée

#### Scenario: Attribut qui redéclare un attribut hérité
- **WHEN** `Thermometre` déclare un attribut `modele` déjà déclaré dans son ancêtre `Equipement`
- **THEN** la compilation échoue avec une erreur qui cite `modele` et les deux classes

### Requirement: Erreurs situées dans leur fichier
Une erreur de lecture d'un fichier de modèle SHALL citer ce fichier, avec la ligne et la colonne. Une erreur de compilation SHALL citer le fichier qui déclare la classe en cause, en plus de la classe et de l'attribut ou de la référence.

#### Scenario: Erreur de syntaxe
- **WHEN** le fichier importé par un fichier de modèle racine s'arrête au milieu d'une classe
- **THEN** la lecture échoue avec une erreur qui cite le fichier importé, la ligne et la colonne

#### Scenario: Type inconnu dans le second fichier
- **WHEN** une classe du fichier importé par un fichier de modèle racine déclare un attribut de type `Entier`
- **THEN** la compilation échoue avec une erreur qui cite le fichier importé, la classe, l'attribut et le type `Entier`

### Requirement: Version du format des fichiers de modèle
La valeur de `formatVersion` d'un fichier de modèle MUST être `0.14`. Une autre version MUST être refusée, avec une erreur qui cite le fichier, la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Version inconnue
- **WHEN** un fichier de modèle déclare `"formatVersion": "0.13"`
- **THEN** la lecture échoue avec une erreur qui cite le fichier, `0.13` et `0.14`

### Requirement: Bornes cohérentes
La borne supérieure (`upperBound`) d'un attribut ou d'une référence, 1 par défaut, MUST valoir -1 (sans limite) ou au moins 1. La borne inférieure (`lowerBound`), 0 par défaut, MUST être positive ou nulle, et MUST NOT dépasser une borne supérieure limitée. Un attribut de borne inférieure 1 ou plus est obligatoire. Sinon, la compilation échoue avec une erreur qui cite la classe, l'attribut ou la référence, et les bornes.

#### Scenario: Attribut obligatoire
- **WHEN** l'attribut `nom` de `Personne` est déclaré avec `lowerBound` à 1
- **THEN** le modèle compilé indique que `nom` est obligatoire, et que `prenom`, déclaré sans `lowerBound`, ne l'est pas

#### Scenario: Borne inférieure négative
- **WHEN** une référence est déclarée avec `lowerBound` à -1
- **THEN** la compilation échoue avec une erreur qui cite la référence et sa borne inférieure

#### Scenario: Bornes inversées
- **WHEN** une référence est déclarée avec `lowerBound` à 3 et `upperBound` à 2
- **THEN** la compilation échoue avec une erreur qui cite la référence et ses deux bornes

#### Scenario: Borne supérieure nulle
- **WHEN** une référence est déclarée avec `upperBound` à 0
- **THEN** la compilation échoue avec une erreur qui cite la référence et sa borne supérieure

#### Scenario: Attribut de borne inférieure 2
- **WHEN** un attribut est déclaré avec `lowerBound` à 2
- **THEN** la compilation échoue avec une erreur qui cite l'attribut et sa borne inférieure

#### Scenario: Bornes d'une liste de valeurs
- **WHEN** un attribut est déclaré avec `lowerBound` à 2 et `upperBound` à 5
- **THEN** la compilation réussit, et l'attribut est obligatoire

#### Scenario: Attribut de borne supérieure nulle
- **WHEN** un attribut est déclaré avec `upperBound` à 0
- **THEN** la compilation échoue avec une erreur qui cite l'attribut et sa borne supérieure

### Requirement: Littéraux uniques dans un énuméré
Deux littéraux d'un même énuméré MUST NOT porter le même nom, ni avoir le même texte dans les fichiers de données. Sinon, la compilation échoue avec une erreur qui cite l'énuméré et le littéral.

#### Scenario: Littéral en double
- **WHEN** l'énuméré `Qualite` déclare les littéraux de noms `BONNE`, `DOUTEUSE`, `BONNE`
- **THEN** la compilation échoue avec une erreur qui cite `Qualite` et `BONNE`

#### Scenario: Texte en double
- **WHEN** un énuméré déclare le littéral de nom `en_cours` et un littéral de nom `actif` et de texte `en_cours`
- **THEN** la compilation échoue avec une erreur qui cite l'énuméré et `en_cours`

### Requirement: Sévérité d'une contrainte
La sévérité d'une contrainte d'une classe (`severity`) SHALL valoir `ERROR`, `WARNING` ou `INFO` ; sans clé `severity`, elle vaut `ERROR`. Toute autre valeur MUST être refusée à la lecture du fichier.

#### Scenario: Sévérité inconnue
- **WHEN** une contrainte d'une classe déclare la sévérité `FATAL`
- **THEN** la lecture échoue avec une erreur qui cite `FATAL`

#### Scenario: Sévérité absente
- **WHEN** une contrainte d'une classe n'a pas de clé `severity`
- **THEN** le modèle compilé lui donne la sévérité `ERROR`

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
- **THEN** elle hérite de `Type`, non de `DataType`, et sa référence de contenance multiple `literals` a pour type `EnumLiteral`, dont l'attribut obligatoire `name` est un `Identifier` et l'attribut facultatif `literal` un `String`

#### Scenario: Références par nom
- **WHEN** on examine le métamodèle compilé
- **THEN** `Class.superClass` est une référence non contenante simple vers `Class`, `Attribute.type` une référence non contenante obligatoire vers `Type`, `Reference.type` une référence non contenante obligatoire vers `Class`, `DataType.baseType` une référence non contenante obligatoire vers `BaseType`, `Reference` a l'attribut booléen `containment`, et `Attribute` n'a plus d'attribut `refersTo`

#### Scenario: Classes de l'éditeur
- **WHEN** le système charge `editor.model.json`, qui importe `ortelia:metamodel`
- **THEN** le chargement réussit ; `Workspace` a la référence de contenance simple `model` vers `Model` et la référence de contenance simple `baseTypes` vers `BaseTypes`, qui a la référence de contenance multiple `types` vers la classe `BaseType` du métamodèle ; `editor.model.json` ne déclare pas de classe `BaseType`

### Requirement: Fichiers de modèle lus comme des données
Un fichier de modèle valide SHALL pouvoir être lu comme les données d'une application dont le modèle est le métamodèle avec les classes de l'éditeur, de racine `Workspace`, avec une source de cible `/model` pour le fichier et la source des types de base, `ortelia:design/base-types.json`, de cible `/baseTypes/types`. Il MUST s'ouvrir sans problème de validation : chaque nom de classe, de type de base, de type de donnée ou d'énuméré qu'il cite est résolu, et chaque nom respecte le motif `Identifier`. Enregistré, puis relu, il MUST donner les mêmes objets, des mêmes classes, avec les mêmes valeurs et les mêmes cibles de références, dans le même ordre ; le modèle compilé depuis le fichier réécrit MUST être le même que depuis l'original. Une seconde écriture MUST donner exactement les mêmes octets que la première.

#### Scenario: Modèle de l'annuaire en données
- **WHEN** une copie de `test-data/annuaire/annuaire.model.json` est ouverte comme source de cible `/model` d'une telle application
- **THEN** l'ouverture réussit sans erreur ni problème de validation, et l'objet `Model` contient un package dont les classes `Racine`, `Annuaire` et `Personne` sont des objets `Class`, dont l'énuméré `SituationFamiliale` contient ses littéraux comme des objets `EnumLiteral`, et dont la référence `personnes` d'`Annuaire` désigne l'objet `Class` nommé `Personne`

#### Scenario: Aller-retour des trois exemples
- **WHEN** des copies de `annuaire.model.json`, `reseau.model.json` et `metamodel.model.json` sont chacune ouvertes comme données de cette application, écrites comme l'enregistrement écrit une source, et relues
- **THEN** chaque fichier relu donne les mêmes objets, classes, valeurs et cibles de références, dans le même ordre, que l'original, et le modèle compilé depuis chaque fichier réécrit est le même que celui compilé depuis l'original

#### Scenario: Écriture stable
- **WHEN** un fichier de modèle réécrit par Ortelia est relu puis enregistré une seconde fois
- **THEN** le second fichier est identique au premier, octet pour octet

### Requirement: Références non contenantes
Une référence SHALL déclarer si elle contient ses objets (`containment`, `true` par défaut). Une référence de `containment` à `false` désigne des objets de sa classe cible, ou de ses sous-classes, sans les contenir ; elle peut être simple ou multiple. La classe cible d'une référence non contenante MUST avoir un attribut identifiant (`identifier`), hérités compris, au plus un, stocké comme un texte (`String` ou type de données dérivé de `String`). Sinon, la compilation échoue avec une erreur qui cite la classe, la référence et sa classe cible. La clé `refersTo` d'un attribut, du format 0.2, est inconnue.

#### Scenario: Référence non contenante
- **WHEN** un modèle déclare dans la classe `Attribute` la référence `{ "name": "type", "type": "Type", "lowerBound": 1, "containment": false }`, et que `Type` a l'attribut identifiant `name` de type `Identifier`, dérivé de `String`
- **THEN** le modèle compilé indique que `type` n'est pas une référence de contenance, et que sa classe cible est `Type`

#### Scenario: Contenance par défaut
- **WHEN** le système lit `test-data/annuaire/annuaire.model.json`, dont aucune référence ne déclare `containment`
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

### Requirement: Conditions décrites par le métamodèle
Le métamodèle SHALL décrire la contrainte d'une classe et ses conditions : une classe par genre de condition, sous-classe de la classe abstraite `Condition`, avec exactement les clés du format. La classe d'une condition `InstanceOf`, qui désigne une classe par son nom, y est une référence non contenante.

#### Scenario: Contrainte et conditions
- **WHEN** on examine le métamodèle compilé
- **THEN** `Constraint` a les attributs `name` (obligatoire), `severity` (énuméré `Severity`) et `message`, sans attribut `feature`, et la référence de contenance simple obligatoire `condition` vers la classe abstraite `Condition`, dont héritent `Compare`, `In`, `IsSet`, `CompareAttributes`, `InstanceOf`, `Unique`, `Cycle`, `And`, `Or` et `Not` ; `InstanceOf.class` est une référence non contenante obligatoire vers `Class` ; `Unique` a la référence de contenance multiple `among` vers `Among`, qui a l'attribut obligatoire `reference` ; `In` a l'attribut obligatoire `path` et la référence de contenance multiple obligatoire `values` vers `InValue`, qui a l'attribut obligatoire `value` ; `op` est de l'énuméré `CompareOp`, de littéraux `EQ`, `NE`, `LT`, `LE`, `GT`, `GE`, `CONTAINS` et `STARTS_WITH`

### Requirement: Contraintes du métamodèle sans problème sur les exemples
Le métamodèle SHALL déclarer les contraintes `bornes`, `cycleHeritage`, `packageUnique`, `identifiantObligatoire`, `facetteMotif`, `facetteLongueurMin`, `facetteLongueurMax`, `facetteMin` et `facetteMax`, chacune avec une clé de message. Les fichiers de modèle des exemples MUST les respecter.

#### Scenario: Exemples sans problème
- **WHEN** des copies de `annuaire.model.json`, `reseau.model.json` et `metamodel.model.json` sont chacune ouvertes comme données de l'éditeur
- **THEN** la validation ne donne aucun problème

### Requirement: Bornes cohérentes dans les données
Les contraintes `bornes` et, sans borne supérieure, `borneSuperieureAbsente` du métamodèle (classe `Feature`, sévérité `ERROR`, même message) SHALL signaler une borne inférieure qui dépasse une borne supérieure limitée, une borne absente valant sa valeur par défaut (0 pour la borne inférieure, 1 pour la borne supérieure).

#### Scenario: Bornes absentes
- **WHEN** un attribut n'a ni `lowerBound` ni `upperBound`, ou seulement une borne inférieure de 1
- **THEN** la contrainte `bornes` ne donne aucun problème pour lui

#### Scenario: Borne inférieure au-delà de la borne supérieure par défaut
- **WHEN** une référence a une borne inférieure de 2 et pas de `upperBound`
- **THEN** la contrainte `borneSuperieureAbsente` donne un problème sur cette référence

#### Scenario: Borne supérieure illimitée
- **WHEN** une référence a une borne inférieure de 5 et une borne supérieure de -1
- **THEN** la contrainte `bornes` ne donne aucun problème pour elle

### Requirement: Héritage sans cycle dans les données
La contrainte `cycleHeritage` du métamodèle (classe `Class`, sévérité `ERROR`, propriété `superClass`) SHALL signaler une classe qui est sa propre super-classe, directement ou de proche en proche.

#### Scenario: Cycle indirect
- **WHEN** la classe `A` a pour super-classe `B`, et `B` a pour super-classe `A`
- **THEN** la contrainte `cycleHeritage` donne un problème sur `A` et un sur `B`, sur leur propriété `superClass`

### Requirement: Noms uniques dans un package
La contrainte `packageUnique` du métamodèle (classe `Package`, sévérité `ERROR`, propriété `name`) SHALL signaler un nom porté par un package voisin. Le métamodèle MUST NOT déclarer de contrainte pour le nom d'une classe, d'un énuméré ou d'un type de donnée : l'identifiant en double de la validation intégrée le signale déjà.

#### Scenario: Deux types de donnée de même nom
- **WHEN** un package contient deux types de donnée `Code`
- **THEN** chacun a un seul problème, l'identifiant en double, sur `name`, et aucun problème de contrainte

#### Scenario: Packages voisins de même nom
- **WHEN** un modèle contient deux packages `annuaire`
- **THEN** la contrainte `packageUnique` donne un problème sur chacun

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

### Requirement: Ordre d'une référence
Une référence SHALL déclarer si l'ordre de ses objets compte (`ordered`, `true` par défaut, comme dans Ecore). L'ordre ne change ni la lecture, ni l'écriture, ni la validation : les objets d'une référence gardent toujours leur ordre, et une référence non ordonnée est écrite dans l'ordre du document. Il dit seulement si un formulaire propose de déplacer ses objets (voir `form-contents`). Le métamodèle SHALL décrire cette clé par l'attribut booléen `ordered` de `Reference`.

#### Scenario: Ordre par défaut
- **WHEN** le système lit `test-data/annuaire/annuaire.model.json`, dont aucune référence ne déclare `ordered`
- **THEN** la référence `personnes` d'`Annuaire` est ordonnée

#### Scenario: Liste non ordonnée
- **WHEN** un modèle déclare la référence `{ "name": "mots", "type": "Mot", "upperBound": -1, "ordered": false }`
- **THEN** le modèle compilé indique que `mots` n'est pas ordonnée, et un fichier de données qui en contient trois objets est relu, puis écrit, avec ces trois objets dans le même ordre

#### Scenario: Ordre dans le métamodèle
- **WHEN** on examine le métamodèle compilé
- **THEN** `Reference` a l'attribut booléen `ordered`, de valeur par défaut `true`

### Requirement: Compilation tolérante
La compilation d'un modèle SHALL continuer après une erreur et rendre toutes ses erreurs, chacune une seule fois et située comme toute erreur de compilation (fichier, classe, propriété). Elle SHALL rendre aussi un modèle partiel : les éléments fautifs y sont écartés, les éléments sains compilés. Un modèle qui a au moins une erreur MUST NOT servir à ouvrir une application.

#### Scenario: Deux erreurs dans deux classes
- **WHEN** le système compile un modèle dont la classe `A` a un attribut de type `Entier` et la classe `B` un attribut de type `Reel`, deux types inconnus
- **THEN** la compilation rend deux erreurs, l'une qui cite `A` et `Entier`, l'autre qui cite `B` et `Reel`

#### Scenario: Attribut au type inconnu écarté
- **WHEN** le système compile un modèle dont la classe `Personne` a l'attribut `nom` de type `String` et l'attribut `age` de type `Entier`
- **THEN** la compilation rend une erreur qui cite `age` et `Entier`, et le modèle partiel contient `Personne` avec l'attribut `nom`, sans attribut `age`

#### Scenario: Super-classe inconnue ignorée
- **WHEN** le système compile un modèle dont la classe `Releve` a pour super-classe `Inconnue`, qui n'existe pas, et déclare l'attribut `valeur`
- **THEN** la compilation rend une erreur qui cite `Releve` et `Inconnue`, et le modèle partiel contient `Releve`, sans super-classe, avec l'attribut `valeur`

#### Scenario: Cycle d'héritage coupé
- **WHEN** le système compile un modèle dont la classe `A` hérite de `B`, et `B` de `A`
- **THEN** la compilation rend une seule erreur de cycle, qui cite `A` et `B`, et dans le modèle partiel, ni `A` ni `B` n'a de super-classe

#### Scenario: Contrainte fautive écartée
- **WHEN** le système compile un modèle dont la classe `Personne` a deux contraintes, `ageConnu`, dont la condition a pour chemin `age`, qui ne désigne rien, puis `nomConnu`, dont la condition a pour chemin `nom`, un attribut de `Personne`
- **THEN** la compilation rend une erreur qui cite `Personne`, `ageConnu` et `age`, et dans le modèle partiel, `Personne` a la seule contrainte `nomConnu`

#### Scenario: Classe en double
- **WHEN** le système compile un modèle dont deux packages déclarent chacun une classe `Point`, la première avec l'attribut `x`
- **THEN** la compilation rend une erreur qui cite `Point`, et dans le modèle partiel, la classe `Point` est la première déclarée, avec l'attribut `x`

#### Scenario: Pas d'erreur en cascade
- **WHEN** le système compile un modèle dont la classe `Releve` a pour super-classe `Inconnue`, et dont la classe `Station` a une référence de contenance `releves` vers `Releve`
- **THEN** la compilation rend une seule erreur, qui cite `Releve` et `Inconnue`

### Requirement: Erreurs de lecture de tous les fichiers
Le chargement d'un modèle réparti sur plusieurs fichiers SHALL rendre l'erreur de lecture (syntaxe, clé inconnue, version, import) de chaque fichier fautif atteint par les imports, et non du premier seulement. Les fichiers ne sont compilés que si tous ont été lus.

#### Scenario: Deux fichiers illisibles
- **WHEN** le système charge un fichier de modèle racine qui importe trois fichiers, dont le premier s'arrête au milieu d'une classe et le troisième contient la clé `atributes`
- **THEN** le chargement rend deux erreurs, l'une qui cite le premier fichier importé, la ligne et la colonne, l'autre qui cite le troisième et la clé `atributes`, et aucune erreur de compilation

#### Scenario: Erreurs de compilation de plusieurs fichiers
- **WHEN** le système charge un fichier de modèle racine et le fichier qu'il importe, lisibles, dont chacun déclare un attribut d'un type inconnu
- **THEN** le chargement rend deux erreurs de compilation, chacune qui cite son fichier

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

### Requirement: Package `ortelia` réservé
Un fichier de modèle d'une application, autre que le métamodèle intégré, MUST NOT déclarer de package nommé `ortelia`, à quelque profondeur que ce soit : son chargement échoue avec une erreur qui cite le fichier et le package `ortelia`. Cette règle vaut pour le fichier racine d'une application et pour tous les fichiers atteints par ses imports ; un modèle compilé comme les données d'une application, tel celui qu'édite l'éditeur de modèles, n'est pas concerné.

#### Scenario: Package `ortelia` déclaré par une application
- **WHEN** le système charge un fichier de modèle d'une application qui déclare un package `ortelia`
- **THEN** le chargement échoue avec une erreur qui cite le fichier et le package `ortelia`

#### Scenario: Copie du métamodèle citée par son chemin
- **WHEN** un fichier de modèle d'une application importe une copie de `metamodel.model.json` par son chemin, au lieu de `ortelia:metamodel`
- **THEN** le chargement échoue avec une erreur qui cite cette copie et le package `ortelia`

#### Scenario: Métamodèle édité comme des données
- **WHEN** l'éditeur de modèles est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`
- **THEN** l'éditeur s'ouvre sans erreur, et l'analyse du modèle édité ne rend aucune erreur de compilation

### Requirement: Classe aux noms qualifiés
Une classe SHALL pouvoir déclarer `qualified`, un booléen, `false` par défaut, qui vaut aussi pour ses sous-classes : le nom écrit de ses objets garde au moins l'identifiant de leur contenant (voir `qualified-names`). Une sous-classe d'une classe `qualified` MUST NOT pouvoir y revenir : sa propre clé, absente ou à `false`, est sans effet.

#### Scenario: Valeur par défaut
- **WHEN** le système lit `test-data/annuaire/annuaire.model.json`, dont aucune classe ne déclare `qualified`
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

### Requirement: Unité d'un type de donnée
Un type de donnée SHALL pouvoir déclarer une unité (`unit`). Un attribut de ce type SHALL avoir cette unité, sauf s'il déclare la sienne.

#### Scenario: Unité héritée du type
- **WHEN** le type `Temperature`, de type de base `Float`, déclare l'unité `degC`, et que l'attribut `mini` est de ce type, sans unité
- **THEN** l'unité de `mini` est `degC`

#### Scenario: Unité propre à l'attribut
- **WHEN** l'attribut `maxi`, de ce type, déclare l'unité `K`
- **THEN** son unité est `K`

### Requirement: Unité déclarée sur un conteneur
Un attribut SHALL pouvoir déclarer `unitFrom`, avec une classe (`of`) et le nom d'un de ses attributs (`path`), hérité ou non. Une classe inconnue, un attribut que la classe n'a pas, ou qui n'est pas de type `String`, MUST être refusé avec une erreur qui cite la classe et l'attribut. Un attribut MUST NOT déclarer à la fois `unit` et `unitFrom`. L'unité de son type de donnée SHALL être ignorée.

#### Scenario: Unité du capteur
- **WHEN** l'attribut `valeur` de `Releve` déclare `"unitFrom": { "of": "Capteur", "path": "unite" }`
- **THEN** le modèle compilé donne pour `valeur` l'attribut `unite` de `Capteur`, et aucune unité fixe

#### Scenario: Attribut absent
- **WHEN** `unitFrom` cite l'attribut `unites`, que `Capteur` n'a pas
- **THEN** la compilation échoue avec une erreur qui cite `Capteur` et `unites`

#### Scenario: Attribut qui n'est pas un texte
- **WHEN** `unitFrom` cite l'attribut `frequence_s`, de type `Int`
- **THEN** la compilation échoue avec une erreur qui cite `frequence_s`

#### Scenario: Deux unités
- **WHEN** un attribut déclare `unit` et `unitFrom`
- **THEN** la compilation échoue avec une erreur qui cite cet attribut

### Requirement: Coordonnée géographique
Un type de donnée SHALL pouvoir déclarer `coordinate`, qui vaut `latitude` ou `longitude`. Son type de base MUST être `Float`, et l'unité de chaque attribut de ce type, déclarée par le type ou par l'attribut, MUST être `deg` ou `rad`. Une erreur MUST citer le type, ou la classe et l'attribut.

#### Scenario: Latitude
- **WHEN** le type `Latitude`, de base `Float`, déclare `"unit": "deg"` et `"coordinate": "latitude"`, et que l'attribut `latitude` de `Station` est de ce type
- **THEN** le modèle compilé donne pour cet attribut une latitude en `deg`

#### Scenario: Type de base refusé
- **WHEN** un type de base `String` déclare `"coordinate": "latitude"`
- **THEN** la compilation échoue avec une erreur qui cite ce type

#### Scenario: Unité refusée
- **WHEN** un type `Latitude` déclare l'unité `m`
- **THEN** la compilation échoue avec une erreur qui cite `Latitude`

#### Scenario: Attribut sans unité
- **WHEN** ni le type `Latitude` ni l'attribut `latitude` de `Station` ne déclarent d'unité
- **THEN** la compilation échoue avec une erreur qui cite `Station` et `latitude`

### Requirement: Attribut à plusieurs valeurs
Un attribut dont la borne supérieure est -1 ou au moins 2 SHALL avoir pour valeur une liste de valeurs de son type, qui gardent leur ordre. Son type, les facettes, l'unité et la coordonnée SHALL s'appliquer à chaque valeur. Il MUST NOT être identifiant, ni être l'attribut que désigne un `unitFrom` ; sinon, la compilation échoue avec une erreur qui cite la classe et l'attribut. Un type de donnée SHALL NOT être une liste, ni une liste avoir pour valeurs des listes.

#### Scenario: Liste de textes
- **WHEN** un modèle déclare l'attribut `{ "name": "tags", "type": "String", "upperBound": -1 }` dans `Station`
- **THEN** la compilation réussit, et le modèle compilé indique que `tags` a plusieurs valeurs, sans limite

#### Scenario: Identifiant à plusieurs valeurs
- **WHEN** un attribut `codes` de borne supérieure -1 a `identifier` à `true`
- **THEN** la compilation échoue avec une erreur qui cite la classe et `codes`

#### Scenario: Unité lue dans une liste
- **WHEN** `unitFrom` cite l'attribut `unites` de `Capteur`, de type `String` et de borne supérieure -1
- **THEN** la compilation échoue avec une erreur qui cite `Capteur` et `unites`

#### Scenario: Erreur en anglais
- **WHEN** l'ouverture d'une application dont le modèle a un identifiant à plusieurs valeurs échoue en anglais
- **THEN** la boîte d'erreur d'ouverture a une ligne en anglais qui cite la classe et l'attribut

### Requirement: Valeurs distinctes
Un attribut SHALL pouvoir déclarer `unique`, faux par défaut : ses valeurs, dans un même objet, doivent alors être distinctes (voir `validation`). Cette clé ne change ni la lecture, ni l'écriture. Le métamodèle SHALL la décrire par l'attribut booléen `unique` d'`Attribute`. Sa contrainte `valeursDistinctesSansListe` (classe `Attribute`, sévérité `WARNING`) SHALL signaler `unique` à `true` sur un attribut dont la borne supérieure est 1 ou absente.

#### Scenario: Valeurs distinctes déclarées
- **WHEN** l'attribut `tags`, de borne supérieure -1, déclare `"unique": true`
- **THEN** la compilation réussit, et le modèle compilé indique que ses valeurs sont distinctes

#### Scenario: Par défaut
- **WHEN** l'attribut `tags` ne déclare pas `unique`
- **THEN** le modèle compilé indique que ses valeurs peuvent se répéter

#### Scenario: Attribut à une valeur
- **WHEN** l'attribut `nom`, sans borne supérieure, a `unique` à `true`
- **THEN** la contrainte `valeursDistinctesSansListe` donne un problème `WARNING` sur cet attribut et sa propriété `unique`, et le modèle se compile
