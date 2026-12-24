## MODIFIED Requirements

### Requirement: Jeux de choix de l'éditeur
`ortelia:design/app.json` SHALL déclarer quatre jeux pour ses boîtes de choix :
- `choix-propriete` : une classe montre les propriétés de sa super-classe, déroulées en ligne, puis ses attributs et ses références ; une référence simple, les propriétés de sa classe cible, déroulées en ligne ;
- `choix-propriete-directe`, dérivé du précédent : une référence n'a pas d'enfant ;
- `choix-classe` : le modèle montre ses packages, un package ses packages puis ses classes, une classe rien ;
- `choix-branche` : une classe montre les références de sa super-classe, déroulées en ligne, puis les siennes ; une référence simple de contenance, celles de sa classe cible, déroulées en ligne.

#### Scenario: Propriétés d'un type de donnée
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, et qu'une boîte du jeu `choix-propriete` montre la classe `DataType`
- **THEN** les enfants de sa racine sont `name`, `pattern`, `min`, `max`, `minLength`, `maxLength` et `baseType`, et la ligne `baseType` a pour seul enfant `name`

#### Scenario: Arbre de la fenêtre inchangé
- **WHEN** l'éditeur est ouvert, et que l'on déplie la classe `Personne` dans l'arbre de la fenêtre
- **THEN** ses enfants sont ses attributs, sans propriété héritée ni propriété d'une classe cible

### Requirement: Chemins des conditions choisis dans l'éditeur
Dans l'éditeur, le chemin pointé d'une condition SHALL se choisir dans une boîte dont la racine est la classe qui porte la contrainte ou, dans la configuration, celle de l'entrée choisissable ou de la présentation qui contient la condition, à travers des références simples :
- un attribut pour `path` d'un `Compare` et d'un `In`, `path` et `other` d'un `CompareAttributes` ;
- un attribut ou une référence non contenante pour `path` d'un `IsSet` ;
- une référence simple pour `path` d'un `InstanceOf`.

#### Scenario: Chemin pointé choisi et enregistré
- **WHEN** dans une copie de `examples` dont la source `modele` lit `metamodel.model.json`, on sélectionne la contrainte `facetteMotif` de `DataType`, ouvre la boîte du champ `Chemin` de la ligne `Comparaison`, choisit `pattern`, applique, puis enregistre
- **THEN** dans le fichier écrit, cette comparaison a `"path": "pattern"`, et le fichier se compile comme modèle

### Requirement: Chemins d'un seul maillon dans l'éditeur
Dans l'éditeur, le `path` d'un `Unique`, un attribut de la classe, et celui d'un `Cycle`, une référence simple de la classe, SHALL se choisir dans une boîte de même racine que ceux des autres conditions, qui ne déplie pas les références.

#### Scenario: Chemin d'un cycle
- **WHEN** on sélectionne la contrainte `cycleHeritage` de `Class`, et que l'on ouvre la boîte du champ `Chemin` de la ligne `Cycle`
- **THEN** la ligne `superClass` est sélectionnée, choisissable et sans enfant, et la ligne `name` n'est pas choisissable

#### Scenario: Attribut d'un `Unique`
- **WHEN** on sélectionne la contrainte `packageUnique` de `Package`, et que l'on ouvre la boîte du champ `Chemin` de la ligne `Unique`
- **THEN** la ligne `name` est sélectionnée et choisissable, et les lignes `packages` et `classes` ne le sont pas

