# Spec Delta

## ADDED Requirements

### Requirement: Facettes des types de donnée
Le modèle compilé SHALL donner, pour chaque attribut d'un type de donnée déclaré, les facettes de ce type et des types dont il dérive : motifs (`pattern`), `min`, `max`, `minLength` et `maxLength`. Un attribut d'un type de base ou d'un énuméré n'a pas de facette. Un motif qui n'est pas une expression régulière valide SHALL faire échouer la compilation, avec une erreur qui cite le type de donnée et son fichier.

#### Scenario: Facette du type Identifier
- **WHEN** on compile le métamodèle, dont le type de donnée `Identifier` déclare le motif `^[A-Za-z_][A-Za-z0-9_]*$`
- **THEN** l'attribut `name` de `Class` a ce motif pour facette, et reste stocké comme un `String`

#### Scenario: Facettes d'un type dérivé d'un type dérivé
- **WHEN** le type `Code` (de type de base `String`) déclare `minLength` 2, et le type `CodeCourt` (de type de base `Code`) déclare `maxLength` 3
- **THEN** un attribut de type `CodeCourt` a les facettes `minLength` 2 et `maxLength` 3

#### Scenario: Attribut d'un type de base
- **WHEN** on compile le modèle de l'annuaire
- **THEN** l'attribut `nom` de `Personne`, de type `String`, n'a aucune facette

#### Scenario: Motif invalide
- **WHEN** un modèle déclare le type de donnée `Code` avec le motif `[A-Z`
- **THEN** la compilation échoue avec une erreur qui cite `Code`

## MODIFIED Requirements

### Requirement: Fichiers de modèle lus comme des données
Un fichier de modèle valide SHALL pouvoir être lu comme les données d'une application dont le modèle est le métamodèle avec les classes de l'éditeur, de racine `Workspace`, avec une source de cible `/model` pour le fichier et la source des types de base, `examples/model-editor/base-types.json`, de cible `/baseTypes/types`. Il MUST s'ouvrir sans problème de validation : chaque nom de classe, de type de base, de type de donnée ou d'énuméré qu'il cite est résolu, et chaque nom respecte le motif `Identifier`. Enregistré, puis relu, il MUST donner les mêmes objets, des mêmes classes, avec les mêmes valeurs et les mêmes cibles de références, dans le même ordre ; le modèle compilé depuis le fichier réécrit MUST être le même que depuis l'original. Une seconde écriture MUST donner exactement les mêmes octets que la première.

#### Scenario: Modèle de l'annuaire en données
- **WHEN** une copie de `examples/annuaire/annuaire.model.json` est ouverte comme source de cible `/model` d'une telle application
- **THEN** l'ouverture réussit sans erreur ni problème de validation, et l'objet `Model` contient un package dont les classes `Racine`, `Annuaire` et `Personne` sont des objets `Class`, dont l'énuméré `SituationFamiliale` contient ses littéraux comme des objets `EnumLiteral`, et dont la référence `personnes` d'`Annuaire` désigne l'objet `Class` nommé `Personne`

#### Scenario: Aller-retour des trois exemples
- **WHEN** des copies de `annuaire.model.json`, `reseau.model.json` et `metamodel.model.json` sont chacune ouvertes comme données de cette application, écrites comme l'enregistrement écrit une source, et relues
- **THEN** chaque fichier relu donne les mêmes objets, classes, valeurs et cibles de références, dans le même ordre, que l'original, et le modèle compilé depuis chaque fichier réécrit est le même que celui compilé depuis l'original

#### Scenario: Écriture stable
- **WHEN** un fichier de modèle réécrit par Ortelia est relu puis enregistré une seconde fois
- **THEN** le second fichier est identique au premier, octet pour octet
