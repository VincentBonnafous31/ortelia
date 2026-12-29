## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.47`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.46"`
- **THEN** la lecture échoue avec une erreur qui cite `0.46` et `0.47`

### Requirement: Options d'un enfant d'arbre vérifiées
Un enfant d'arbre SHALL accepter trois clés facultatives : `inline`, un booléen (faux par défaut) ; `class`, qui MUST nommer la classe cible du dernier maillon du chemin ou une de ses sous-classes ; et `when`, une condition qui MUST être vérifiée contre la classe de la présentation, comme la condition `visible` d'un élément de formulaire. Une erreur est située dans l'enfant.

#### Scenario: Héritage déroulé
- **WHEN** la présentation de `Class` d'un jeu déclare l'enfant `{ "path": "superClass", "inline": true }`
- **THEN** la vérification réussit

#### Scenario: Condition sur une propriété absente
- **WHEN** la présentation de `Reference` d'un jeu déclare l'enfant `{ "path": "type", "when": { "_type_": "IsSet", "path": "unit" } }`, et que `Reference` n'a pas de propriété `unit`
- **THEN** la vérification échoue avec une erreur qui cite `Reference` et `unit`, située dans l'enfant

#### Scenario: Classe d'un enfant
- **WHEN** la présentation de `Labels` d'un jeu déclare l'enfant `{ "path": "items", "class": "TextLabel" }`, et que `items` contient des `Label`, classe mère de `TextLabel`
- **THEN** la vérification réussit

#### Scenario: Classe étrangère à l'enfant
- **WHEN** cet enfant déclare `"class": "Icon"`
- **THEN** la vérification échoue avec une erreur qui cite `Labels`, `items` et `Icon`, située dans l'enfant

### Requirement: Enfants d'un arbre de la fenêtre
Pour une vue arbre de la fenêtre, chaque enfant d'arbre de son jeu et de ses parents SHALL être un seul maillon, une référence de contenance, sans `inline`, `class` ni `when` : les autres enfants ne sont permis que dans l'arbre d'une boîte de choix. Sinon, la vérification échoue avec une erreur qui cite la vue, la classe et le chemin.

#### Scenario: Héritage déroulé dans l'arbre de la fenêtre
- **WHEN** l'arbre de la vue `arbre` de l'éditeur utilise le jeu par défaut, et que la présentation de `Class` du jeu par défaut déclare `{ "path": "superClass", "inline": true }`
- **THEN** la vérification échoue avec une erreur qui cite `arbre`, `Class` et `superClass`

#### Scenario: Héritage déroulé dans un jeu de choix
- **WHEN** seul le jeu `choix-propriete`, qu'aucune vue arbre n'utilise, déclare cet enfant
- **THEN** la vérification réussit
