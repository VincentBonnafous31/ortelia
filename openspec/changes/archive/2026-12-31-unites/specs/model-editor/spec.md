## MODIFIED Requirements

### Requirement: Formulaire d'un type de donnée
La présentation de `DataType` de l'éditeur SHALL déclarer un formulaire : le champ `Nom`, la liste `Type de base`, puis le groupe `Chaîne` (`Motif`, `Longueur minimale`, `Longueur maximale`) et le groupe `Nombre` (`Unité`, `Minimum`, `Maximum`). Le groupe `Chaîne` SHALL être visible si le type de base est `String` ou si l'une de ses facettes a une valeur ; le groupe `Nombre`, si le type de base est `Int` ou `Float`, ou si l'un de ses champs a une valeur.

#### Scenario: Type de donnée de base String
- **WHEN** on sélectionne le type de donnée `TexteLong` de l'annuaire, de type de base `String`, sans facette
- **THEN** le formulaire montre `Nom`, `Type de base`, et le groupe `Chaîne` avec `Motif`, `Longueur minimale` et `Longueur maximale` ; le groupe `Nombre` est masqué

#### Scenario: Type de base changé avant Appliquer
- **WHEN** dans ce formulaire, on choisit `Int` dans la liste `Type de base`, sans appliquer
- **THEN** le groupe `Nombre`, avec `Unité`, `Minimum` et `Maximum`, est montré, et le groupe `Chaîne` est masqué

#### Scenario: Type de base sans facette
- **WHEN** on choisit `Boolean` comme type de base d'un type de donnée sans facette
- **THEN** ni le groupe `Chaîne` ni le groupe `Nombre` n'est montré

#### Scenario: Facette sans objet gardée visible
- **WHEN** on choisit `Int` comme type de base d'un type de donnée de type de base `String` qui a le motif `^[A-Z]`
- **THEN** les groupes `Chaîne` et `Nombre` sont tous deux montrés, et le champ `Motif` vaut toujours `^[A-Z]`

#### Scenario: Titres en anglais
- **WHEN** la langue courante passe à `en`, le type de donnée `TexteLong` étant sélectionné
- **THEN** le titre du groupe montré est `Text` ; avec `Int` pour type de base, celui du groupe montré est `Number`

### Requirement: Jeux de choix de l'éditeur
`ortelia:design/app.json` SHALL déclarer, entre autres, quatre jeux pour ses boîtes de choix :
- `choix-propriete` : une classe montre les propriétés de sa super-classe, déroulées en ligne, puis ses attributs et ses références ; une référence simple, les propriétés de sa classe cible, déroulées en ligne ;
- `choix-propriete-directe`, dérivé du précédent : une référence n'a pas d'enfant ;
- `choix-classe` : le modèle montre ses packages, un package ses packages puis ses classes, une classe rien ;
- `choix-branche` : une classe montre les références de sa super-classe, déroulées en ligne, puis les siennes ; une référence simple de contenance, celles de sa classe cible, déroulées en ligne.

#### Scenario: Propriétés d'un type de donnée
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, et qu'une boîte du jeu `choix-propriete` montre la classe `DataType`
- **THEN** les enfants de sa racine sont `name`, `unit`, `pattern`, `min`, `max`, `minLength`, `maxLength` et `baseType`, et la ligne `baseType` a pour seul enfant `name`

#### Scenario: Arbre de la fenêtre inchangé
- **WHEN** l'éditeur est ouvert, et que l'on déplie la classe `Personne` dans l'arbre de la fenêtre
- **THEN** ses enfants sont ses attributs, sans propriété héritée ni propriété d'une classe cible

## ADDED Requirements

### Requirement: Unité choisie dans l'éditeur
Le champ `Unité` d'un attribut et d'un type de donnée SHALL avoir un bouton qui ouvre une boîte de choix : les grandeurs d'Ortelia, puis celles de l'application, et sous chacune ses unités, avec leur symbole. Seule une unité SHALL être choisissable. Le champ SHALL rester modifiable, pour une unité que le catalogue n'a pas.

#### Scenario: Unité d'un attribut
- **WHEN** dans le formulaire de l'attribut `altitude`, on ouvre la boîte de l'unité et choisit `km` sous `Distance`, puis applique
- **THEN** le modèle enregistré donne à `altitude` l'unité `km`

#### Scenario: Unité d'un type de donnée
- **WHEN** on donne l'unité `degC` au type de donnée `Temperature`, et que l'on applique
- **THEN** dans l'aperçu, le libellé des attributs de ce type se termine par `(°C)`

#### Scenario: Unité saisie
- **WHEN** on saisit `hPa` dans le champ, et que l'on applique
- **THEN** l'unité de l'attribut est `hPa`
