## MODIFIED Requirements

### Requirement: Lecture des fichiers de modèle
Le système SHALL lire un modèle depuis un fichier `*.model.json` racine au format 0.8 et les fichiers qu'il importe (voir `model-imports`) : packages, éventuellement imbriqués, contenant des classes, des énumérés et des types de données. Une classe déclare ses attributs (`attributes`), ses références (`references`), de contenance ou non (voir « Références non contenantes »), et ses contraintes (`constraints`, voir `model-constraints`). Un fichier mal formé, ou qui contient une clé inconnue, MUST être refusé avec une erreur qui le dit.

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
La valeur de `formatVersion` d'un fichier de modèle MUST être `0.8`. Une autre version MUST être refusée, avec une erreur qui cite le fichier, la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Version inconnue
- **WHEN** un fichier de modèle déclare `"formatVersion": "0.7"`
- **THEN** la lecture échoue avec une erreur qui cite le fichier, `0.7` et `0.8`

### Requirement: Métamodèle décrit avec lui-même
Le fichier `examples/model-editor/metamodel.model.json` SHALL décrire le format des fichiers de modèle avec ce même format, et se compiler. Sa racine est la classe `Model`. Il MUST accepter exactement ce que le format accepte : chaque clé d'un fichier de modèle y est un attribut ou une référence de la classe de l'objet, obligatoire là où la clé l'est. Une clé dont la valeur désigne un autre objet du modèle par son nom (super-classe, type d'un attribut ou d'une référence, type de base d'un type de donnée) y est une référence non contenante. Il SHALL déclarer aussi la classe `BaseType`, qui hérite de `Type` et ne décrit aucune clé d'un fichier de modèle : un type de base, prédéfini, que le type de base d'un type de donnée désigne. Le fichier `examples/model-editor/editor.model.json`, propre à l'éditeur, SHALL déclarer, en plus, les classes qui ne décrivent aucun fichier de modèle et ne servent qu'à l'éditeur : sa racine, `Workspace`, et le groupe des types de base, `BaseTypes`.

#### Scenario: Compilation du métamodèle
- **WHEN** le système compile `examples/model-editor/metamodel.model.json`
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

### Requirement: Erreurs de lecture de tous les fichiers
Le chargement d'un modèle réparti sur plusieurs fichiers SHALL rendre l'erreur de lecture (syntaxe, clé inconnue, version, import) de chaque fichier fautif atteint par les imports, et non du premier seulement. Les fichiers ne sont compilés que si tous ont été lus.

#### Scenario: Deux fichiers illisibles
- **WHEN** le système charge un fichier de modèle racine qui importe trois fichiers, dont le premier s'arrête au milieu d'une classe et le troisième contient la clé `atributes`
- **THEN** le chargement rend deux erreurs, l'une qui cite le premier fichier importé, la ligne et la colonne, l'autre qui cite le troisième et la clé `atributes`, et aucune erreur de compilation

#### Scenario: Erreurs de compilation de plusieurs fichiers
- **WHEN** le système charge un fichier de modèle racine et le fichier qu'il importe, lisibles, dont chacun déclare un attribut d'un type inconnu
- **THEN** le chargement rend deux erreurs de compilation, chacune qui cite son fichier

### Requirement: Métamodèle intégré à Ortelia
Ortelia SHALL inclure dans l'exécutable le métamodèle (`examples/model-editor/metamodel.model.json`). Un fichier de modèle l'importe par le nom réservé `ortelia:metamodel`, et une application peut le citer comme modèle racine par ce nom (voir `app-config`), sans fichier sur le disque. Les classes, énumérés et types de donnée qui en viennent SHALL être reconnus comme ceux du métamodèle intégré (voir `model-analysis`). Le métamodèle intégré MUST se compiler sans erreur ; un test le vérifie.

#### Scenario: Métamodèle intégré compilé
- **WHEN** le système compile le métamodèle intégré
- **THEN** la compilation réussit, sans erreur, et la classe `Model` du modèle compilé est reconnue comme celle du métamodèle intégré

#### Scenario: Classes de l'éditeur avec le métamodèle intégré
- **WHEN** le système charge `examples/model-editor/editor.model.json`, qui importe `ortelia:metamodel`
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
- **WHEN** l'éditeur de modèles est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`
- **THEN** l'éditeur s'ouvre sans erreur, et l'analyse du modèle édité ne rend aucune erreur de compilation
