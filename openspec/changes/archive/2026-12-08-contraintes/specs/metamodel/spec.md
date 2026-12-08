## MODIFIED Requirements

### Requirement: Lecture des fichiers de modèle
Le système SHALL lire un modèle depuis un ou plusieurs fichiers `*.model.json` au format 0.4 : packages, éventuellement imbriqués, contenant des classes, des énumérés et des types de données. Une classe déclare ses attributs (`attributes`), ses références (`references`), de contenance ou non (voir « Références non contenantes »), et ses contraintes (`constraints`, voir `model-constraints`). Un fichier mal formé, ou qui contient une clé inconnue, MUST être refusé avec une erreur qui le dit.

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
La valeur de `formatVersion` d'un fichier de modèle MUST être `0.4`. Une autre version MUST être refusée, avec une erreur qui cite le fichier, la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Version inconnue
- **WHEN** un fichier de modèle déclare `"formatVersion": "0.3"`
- **THEN** la lecture échoue avec une erreur qui cite le fichier, `0.3` et `0.4`

### Requirement: Sévérité d'une contrainte
La sévérité d'une contrainte d'une classe (`severity`) SHALL valoir `ERROR`, `WARNING` ou `INFO` ; sans clé `severity`, elle vaut `ERROR`. Toute autre valeur MUST être refusée à la lecture du fichier.

#### Scenario: Sévérité inconnue
- **WHEN** une contrainte d'une classe déclare la sévérité `FATAL`
- **THEN** la lecture échoue avec une erreur qui cite `FATAL`

#### Scenario: Sévérité absente
- **WHEN** une contrainte d'une classe n'a pas de clé `severity`
- **THEN** le modèle compilé lui donne la sévérité `ERROR`

## ADDED Requirements

### Requirement: Conditions décrites par le métamodèle
Le métamodèle SHALL décrire la contrainte d'une classe et ses conditions : une classe par genre de condition, sous-classe de la classe abstraite `Condition`, avec exactement les clés du format. La classe d'une condition `InstanceOf`, qui désigne une classe par son nom, y est une référence non contenante.

#### Scenario: Contrainte et conditions
- **WHEN** on examine le métamodèle compilé
- **THEN** `Constraint` a les attributs `name` (obligatoire), `severity` (énuméré `Severity`), `message` et `feature`, et la référence de contenance simple obligatoire `condition` vers la classe abstraite `Condition`, dont héritent `Compare`, `IsSet`, `CompareAttributes`, `InstanceOf`, `Unique`, `Cycle`, `And`, `Or` et `Not` ; `InstanceOf.class` est une référence non contenante obligatoire vers `Class` ; `Unique` a la référence de contenance multiple `among` vers `Among`, qui a l'attribut obligatoire `reference` ; `op` est de l'énuméré `CompareOp`

### Requirement: Contraintes du métamodèle sans problème sur les exemples
Le métamodèle SHALL déclarer les contraintes `bornes`, `cycleHeritage`, `packageUnique` et `identifiantObligatoire`, chacune avec une clé de message. Les fichiers de modèle des exemples MUST les respecter.

#### Scenario: Exemples sans problème
- **WHEN** des copies de `annuaire.model.json`, `reseau.model.json` et `metamodel.model.json` sont chacune ouvertes comme données de l'éditeur
- **THEN** la validation ne donne aucun problème

### Requirement: Bornes cohérentes dans les données
La contrainte `bornes` du métamodèle (classe `Feature`, sévérité `ERROR`, propriété `lowerBound`) SHALL signaler une borne inférieure qui dépasse une borne supérieure limitée, une borne absente valant sa valeur par défaut (0 pour la borne inférieure, 1 pour la borne supérieure).

#### Scenario: Bornes absentes
- **WHEN** un attribut n'a ni `lowerBound` ni `upperBound`, ou seulement une borne inférieure de 1
- **THEN** la contrainte `bornes` ne donne aucun problème pour lui

#### Scenario: Borne inférieure au-delà de la borne supérieure par défaut
- **WHEN** une référence a une borne inférieure de 2 et pas de `upperBound`
- **THEN** la contrainte `bornes` donne un problème sur cette référence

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
La contrainte `identifiantObligatoire` du métamodèle (classe `Attribute`, sévérité `WARNING`, propriété `lowerBound`) SHALL signaler un attribut identifiant (`identifier` à `true`) dont la borne inférieure n'est pas 1.

#### Scenario: Identifiant facultatif
- **WHEN** un attribut a `identifier` à `true` et pas de borne inférieure
- **THEN** la contrainte `identifiantObligatoire` donne un problème `WARNING` sur cet attribut et sa propriété `lowerBound`
