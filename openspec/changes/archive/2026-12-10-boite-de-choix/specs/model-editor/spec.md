## ADDED Requirements

### Requirement: Jeux de choix de l'éditeur
`examples/model-editor/app.json` SHALL déclarer trois jeux pour ses boîtes de choix :
- `choix-propriete` : une classe montre les propriétés de sa super-classe, déroulées en ligne, puis ses attributs et ses références ; une référence simple, les propriétés de sa classe cible, déroulées en ligne ;
- `choix-propriete-directe`, dérivé du précédent : une référence n'a pas d'enfant ;
- `choix-classe` : le modèle montre ses packages, un package ses packages puis ses classes, une classe rien.

#### Scenario: Propriétés d'un type de donnée
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, et qu'une boîte du jeu `choix-propriete` montre la classe `DataType`
- **THEN** les enfants de sa racine sont `name`, `pattern`, `min`, `max`, `minLength`, `maxLength` et `baseType`, et la ligne `baseType` a pour seul enfant `name`

#### Scenario: Arbre de la fenêtre inchangé
- **WHEN** l'éditeur est ouvert, et que l'on déplie la classe `Personne` dans l'arbre de la fenêtre
- **THEN** ses enfants sont ses attributs, sans propriété héritée ni propriété d'une classe cible

### Requirement: Chemins des conditions choisis dans l'éditeur
Dans l'éditeur, le chemin pointé d'une condition SHALL se choisir dans une boîte de source `..`, la classe qui porte la contrainte, à travers des références simples :
- un attribut pour `path` d'un `Compare`, `path` et `other` d'un `CompareAttributes` ;
- un attribut ou une référence non contenante pour `path` d'un `IsSet` ;
- une référence simple pour `path` d'un `InstanceOf`.

#### Scenario: Chemin pointé choisi et enregistré
- **WHEN** dans une copie de `examples` dont la source `modele` lit `metamodel.model.json`, on sélectionne la contrainte `facetteMotif` de `DataType`, ouvre la boîte du champ `Chemin` de la ligne `Comparaison`, choisit `pattern`, applique, puis enregistre
- **THEN** dans le fichier écrit, cette comparaison a `"path": "pattern"`, et le fichier se compile comme modèle

### Requirement: Chemins non saisis dans l'éditeur
Dans l'éditeur, les champs des chemins des conditions (`path` de chaque condition, `other` d'un `CompareAttributes`) SHALL être non modifiables (`editable: false`) : un chemin ne se saisit pas, il se choisit dans la boîte.

#### Scenario: Chemin non saisi
- **WHEN** on sélectionne la contrainte `facetteMotif` de `DataType`
- **THEN** le champ `Chemin` de la ligne `Comparaison` est désactivé, et son bouton de choix est actif

### Requirement: Chemins d'un seul maillon dans l'éditeur
Dans l'éditeur, le `path` d'un `Unique`, un attribut de la classe, et celui d'un `Cycle`, une référence simple de la classe, SHALL se choisir dans une boîte de source `..` qui ne déplie pas les références.

#### Scenario: Chemin d'un cycle
- **WHEN** on sélectionne la contrainte `cycleHeritage` de `Class`, et que l'on ouvre la boîte du champ `Chemin` de la ligne `Cycle`
- **THEN** la ligne `superClass` est sélectionnée, choisissable et sans enfant, et la ligne `name` n'est pas choisissable

#### Scenario: Attribut d'un `Unique`
- **WHEN** on sélectionne la contrainte `packageUnique` de `Package`, et que l'on ouvre la boîte du champ `Chemin` de la ligne `Unique`
- **THEN** la ligne `name` est sélectionnée et choisissable, et les lignes `packages` et `classes` ne le sont pas

### Requirement: Classes choisies dans l'arbre des packages
Dans l'éditeur, la classe d'un `InstanceOf`, le type d'une référence et la super-classe d'une classe SHALL se choisir aussi dans une boîte de source `/model`, du jeu `choix-classe`, où seules les classes sont choisissables. La liste de ces champs reste.

#### Scenario: Super-classe choisie dans l'arbre
- **WHEN** l'éditeur montre la classe `Personne` de l'annuaire, que l'on ouvre la boîte du champ `Super-classe`, choisit la classe `Annuaire` dans le package `annuaire`, puis applique
- **THEN** la super-classe de `Personne` est `Annuaire`, et la liste du champ montre `Classe : Annuaire`

#### Scenario: Package non choisissable
- **WHEN** dans cette boîte, on sélectionne la ligne du package `annuaire`
- **THEN** « Choisir » est grisé
