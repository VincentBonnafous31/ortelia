## MODIFIED Requirements

### Requirement: Lecture des fichiers de modèle
Le système SHALL lire un modèle depuis un ou plusieurs fichiers `*.model.json` au format 0.2 : packages, éventuellement imbriqués, contenant des classes, des énumérés et des types de données. Une classe déclare ses attributs (`attributes`) et ses références de contenance (`references`). Un fichier mal formé, ou qui contient une clé inconnue, MUST être refusé avec une erreur qui le dit.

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
Un énuméré SHALL déclarer une liste ordonnée de littéraux, chacun un objet qui porte son nom (`name`), et un attribut de ce type prend l'un de ces littéraux pour valeur. Un énuméré n'a pas de type de base : la clé `baseType` y est inconnue. Un type de données déclaré avec un type de base (`baseType`, obligatoire) SHALL être stocké comme ce type de base.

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

### Requirement: Version du format des fichiers de modèle
La valeur de `formatVersion` d'un fichier de modèle MUST être `0.2`. Une autre version MUST être refusée, avec une erreur qui cite le fichier, la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Version inconnue
- **WHEN** un fichier de modèle déclare `"formatVersion": "0.1"`
- **THEN** la lecture échoue avec une erreur qui cite le fichier, `0.1` et `0.2`

### Requirement: Littéraux uniques dans un énuméré
Deux littéraux d'un même énuméré MUST NOT porter le même nom. Sinon, la compilation échoue avec une erreur qui cite l'énuméré et le littéral.

#### Scenario: Littéral en double
- **WHEN** l'énuméré `Qualite` déclare les littéraux de noms `BONNE`, `DOUTEUSE`, `BONNE`
- **THEN** la compilation échoue avec une erreur qui cite `Qualite` et `BONNE`

## ADDED Requirements

### Requirement: Sévérité d'une contrainte
La sévérité d'une contrainte d'une classe (`severity`) SHALL valoir `ERROR`, `WARNING` ou `INFO` ; sans clé `severity`, la contrainte n'en a pas. Toute autre valeur MUST être refusée à la lecture du fichier.

#### Scenario: Sévérité inconnue
- **WHEN** une contrainte d'une classe déclare la sévérité `FATAL`
- **THEN** la lecture échoue avec une erreur qui cite `FATAL`

### Requirement: Métamodèle décrit avec lui-même
Le fichier `examples/model-editor/metamodel.model.json` SHALL décrire le format des fichiers de modèle avec ce même format, et se compiler. Sa racine est la classe `Model`. Il MUST accepter exactement ce que le format accepte : chaque clé d'un fichier de modèle y est un attribut ou une référence de contenance de la classe de l'objet, obligatoire là où la clé l'est.

#### Scenario: Compilation du métamodèle
- **WHEN** le système compile `examples/model-editor/metamodel.model.json`
- **THEN** la compilation réussit, et le modèle contient les classes `Model`, `Package`, `Class`, `Feature`, `Attribute`, `Reference`, `Type`, `DataType`, `Enum`, `EnumLiteral` et `Constraint`, dont `Feature` et `Type` abstraites

#### Scenario: Littéraux contenus par leur énuméré
- **WHEN** on examine la classe `Enum` du métamodèle compilé
- **THEN** elle hérite de `Type`, non de `DataType`, et sa référence de contenance multiple `literals` a pour type `EnumLiteral`, dont l'attribut obligatoire `name` est un `Identifier`

### Requirement: Fichiers de modèle lus comme des données
Un fichier de modèle valide SHALL pouvoir être lu comme les données d'une application dont le modèle est le métamodèle, avec une source de cible `/`. Enregistré, puis relu, il MUST donner les mêmes objets, des mêmes classes, avec les mêmes valeurs, dans le même ordre ; le modèle compilé depuis le fichier réécrit MUST être le même que depuis l'original. Une seconde écriture MUST donner exactement les mêmes octets que la première.

#### Scenario: Modèle de l'annuaire en données
- **WHEN** une copie de `examples/annuaire/annuaire.model.json` est ouverte comme source de cible `/` d'une application de modèle le métamodèle
- **THEN** l'ouverture réussit sans erreur ni diagnostic, et la racine, de classe `Model`, contient un package dont les classes `Racine`, `Annuaire` et `Personne` sont des objets `Class`, et dont l'énuméré `SituationFamiliale` contient ses littéraux comme des objets `EnumLiteral`

#### Scenario: Aller-retour des trois exemples
- **WHEN** des copies de `annuaire.model.json`, `reseau.model.json` et `metamodel.model.json` sont chacune ouvertes comme données du métamodèle, écrites comme l'enregistrement écrit une source, et relues
- **THEN** chaque fichier relu donne les mêmes objets, classes et valeurs, dans le même ordre, que l'original, et le modèle compilé depuis chaque fichier réécrit est le même que celui compilé depuis l'original

#### Scenario: Écriture stable
- **WHEN** un fichier de modèle réécrit par Ortelia est relu puis enregistré une seconde fois
- **THEN** le second fichier est identique au premier, octet pour octet

## REMOVED Requirements

### Requirement: Clé `$schema` acceptée dans les fichiers de modèle
**Reason**: un chemin relatif vers `schemas/` ne vaut plus rien dès que l'application est copiée ou déployée dans un autre dossier, et la clé n'est pas une donnée du métamodèle. La validation reste celle qu'Ortelia fait à l'ouverture.
**Migration**: retirer la clé `$schema` des fichiers de modèle ; dans le dépôt, l'éditeur de texte associe les fichiers `*.model.json` à leur schéma par leur nom (`.vscode/settings.json`).
