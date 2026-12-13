# Spec Delta

## MODIFIED Requirements

### Requirement: Lecture des fichiers de modèle
Le système SHALL lire un modèle depuis un ou plusieurs fichiers `*.model.json` au format 0.7 : packages, éventuellement imbriqués, contenant des classes, des énumérés et des types de données. Une classe déclare ses attributs (`attributes`), ses références (`references`), de contenance ou non (voir « Références non contenantes »), et ses contraintes (`constraints`, voir `model-constraints`). Un fichier mal formé, ou qui contient une clé inconnue, MUST être refusé avec une erreur qui le dit.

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
La valeur de `formatVersion` d'un fichier de modèle MUST être `0.7`. Une autre version MUST être refusée, avec une erreur qui cite le fichier, la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Version inconnue
- **WHEN** un fichier de modèle déclare `"formatVersion": "0.6"`
- **THEN** la lecture échoue avec une erreur qui cite le fichier, `0.6` et `0.7`

### Requirement: Conditions décrites par le métamodèle
Le métamodèle SHALL décrire la contrainte d'une classe et ses conditions : une classe par genre de condition, sous-classe de la classe abstraite `Condition`, avec exactement les clés du format. La classe d'une condition `InstanceOf`, qui désigne une classe par son nom, y est une référence non contenante.

#### Scenario: Contrainte et conditions
- **WHEN** on examine le métamodèle compilé
- **THEN** `Constraint` a les attributs `name` (obligatoire), `severity` (énuméré `Severity`) et `message`, sans attribut `feature`, et la référence de contenance simple obligatoire `condition` vers la classe abstraite `Condition`, dont héritent `Compare`, `In`, `IsSet`, `CompareAttributes`, `InstanceOf`, `Unique`, `Cycle`, `And`, `Or` et `Not` ; `InstanceOf.class` est une référence non contenante obligatoire vers `Class` ; `Unique` a la référence de contenance multiple `among` vers `Among`, qui a l'attribut obligatoire `reference` ; `In` a l'attribut obligatoire `path` et la référence de contenance multiple obligatoire `values` vers `InValue`, qui a l'attribut obligatoire `value` ; `op` est de l'énuméré `CompareOp`, de littéraux `EQ`, `NE`, `LT`, `LE`, `GT`, `GE`, `CONTAINS` et `STARTS_WITH`
