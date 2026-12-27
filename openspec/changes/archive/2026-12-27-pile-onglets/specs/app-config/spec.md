## ADDED Requirements

### Requirement: Pile d'onglets
Un contenu de la fenêtre dont `_type_` vaut `TabStack` SHALL être une pile d'onglets : un identifiant (`id`), un poids optionnel (`weight`), un titre optionnel (`title`) et des enfants (`children`), au moins deux, chacun une vue, un split ou une pile. Avec moins de deux enfants, la lecture échoue avec une erreur qui cite la pile et leur nombre.

#### Scenario: Pile de deux vues
- **WHEN** `window.content` vaut une pile `fiches` de la vue table `personnes` et de la vue formulaire `proprietes`
- **THEN** la lecture réussit, et le contenu est la pile `fiches`, avec ses deux vues dans cet ordre

#### Scenario: Pile dans un split
- **WHEN** le second enfant d'un split est une pile dont un enfant est un split de deux vues
- **THEN** la lecture réussit, et les vues de la fenêtre sont toutes trouvées, dans l'ordre de `app.json`

#### Scenario: Un seul onglet
- **WHEN** la pile `fiches` n'a qu'un enfant
- **THEN** la lecture échoue avec une erreur qui cite `fiches` et `1`

#### Scenario: Clé d'un split
- **WHEN** la pile `fiches` déclare la clé `direction`
- **THEN** la lecture échoue avec une erreur qui cite `direction`

### Requirement: Titre d'un onglet
Une vue, un split et une pile SHALL pouvoir déclarer un titre (`title`), une clé de libellé, montré quand ils sont l'enfant d'une pile, et sans effet ailleurs. Une clé citée par un titre SHALL compter comme utilisée. Une clé sans libellé SHALL être traitée comme celle du titre de la fenêtre : l'ouverture réussit, et la clé est signalée parmi les libellés manquants.

#### Scenario: Titre déclaré
- **WHEN** la vue `personnes` déclare le titre `onglet-personnes`, une clé qui a ses textes dans `labels`
- **THEN** la lecture réussit, sans avertissement de texte inutilisé

#### Scenario: Titre sans libellé
- **WHEN** l'enfant d'une pile déclare le titre `absent`, que `labels` n'a pas
- **THEN** l'application s'ouvre, l'onglet montre `#absent#`, et `absent` est parmi les libellés manquants

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.41`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.40"`
- **THEN** la lecture échoue avec une erreur qui cite `0.40` et `0.41`

### Requirement: Contenu de la fenêtre
Le contenu de la fenêtre SHALL être un objet polymorphe dont `_type_` vaut `View`, `Split` ou `TabStack` (voir « Pile d'onglets »). Une vue a un identifiant (`id`), un poids optionnel (`weight`) et un widget (`widget`, objet polymorphe dont `_type_` vaut `Table`, `Empty`, `Form` ou `Tree`), qui porte ses données et ses canaux. Un split a un identifiant (`id`), une direction (`direction`), un poids optionnel (`weight`) et des enfants (`children`), chacun une vue, un split ou une pile d'onglets. Un `_type_` inconnu MUST être refusé, avec une erreur qui le cite.

#### Scenario: Vue table
- **WHEN** `window.content` vaut `{ "_type_": "View", "id": "personnes", "widget": { "_type_": "Table", "data": "/annuaire/personnes" } }`
- **THEN** la lecture réussit, et le contenu est la vue `personnes`, dont le widget est une table de données `/annuaire/personnes`

#### Scenario: Split de deux vues
- **WHEN** `window.content` est un split `principal` de direction `horizontal`, dont les enfants sont une vue table `personnes`, de poids 65, et une vue `proprietes`, de poids 35, de widget `{ "_type_": "Empty" }`
- **THEN** la lecture réussit, et le contenu est le split `principal`, avec ses deux vues dans cet ordre

#### Scenario: Contenu absent
- **WHEN** `window` ne déclare pas de clé `content`
- **THEN** la lecture réussit, et la fenêtre n'a pas de contenu

#### Scenario: Vue formulaire
- **WHEN** une vue `proprietes` a pour widget `{ "_type_": "Form", "class": "Personne" }`
- **THEN** la lecture réussit, et la vue `proprietes` est une vue formulaire de la classe `Personne`

#### Scenario: Vue arbre
- **WHEN** une vue `arbre` a pour widget `{ "_type_": "Tree", "data": "/", "expandLevels": 2 }`
- **THEN** la lecture réussit, et la vue `arbre` est une vue arbre de données `/`, à deux niveaux dépliés

#### Scenario: Conteneur inconnu
- **WHEN** `window.content` a pour `_type_` `Tabs`
- **THEN** la lecture échoue avec une erreur qui cite `Tabs`

#### Scenario: Widget inconnu
- **WHEN** le widget d'une vue a pour `_type_` `Chart`
- **THEN** la lecture échoue avec une erreur qui cite `Chart`

### Requirement: Identifiants uniques dans la fenêtre
Les identifiants des vues, des splits et des piles d'onglets de la fenêtre, à toute profondeur, SHALL former un seul espace de noms : deux d'entre eux MUST NOT être égaux, même s'ils sont de genres différents. Sinon, la lecture échoue avec une erreur qui cite l'identifiant.

#### Scenario: Deux vues de même identifiant
- **WHEN** deux vues de la fenêtre ont l'identifiant `personnes`
- **THEN** la lecture échoue avec une erreur qui cite `personnes`

#### Scenario: Une vue et un split de même identifiant
- **WHEN** le split de la fenêtre et l'une de ses vues ont l'identifiant `principal`
- **THEN** la lecture échoue avec une erreur qui cite `principal`
