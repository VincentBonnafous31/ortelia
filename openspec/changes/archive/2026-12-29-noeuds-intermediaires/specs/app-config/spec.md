## MODIFIED Requirements

### Requirement: Options d'un enfant d'arbre vérifiées
Un enfant d'arbre SHALL accepter cinq clés facultatives : `group`, un booléen (faux par défaut), qui ajoute un nœud intermédiaire (voir `tree-view`), et `icon`, l'icône de ce nœud, qui MUST être déclarée ; `inline`, un booléen (faux par défaut) ; `class`, qui MUST nommer la classe cible du dernier maillon du chemin ou une de ses sous-classes ; et `when`, une condition qui MUST être vérifiée contre la classe de la présentation, comme la condition `visible` d'un élément de formulaire. Une erreur est située dans l'enfant.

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

#### Scenario: Icône d'un nœud intermédiaire inconnue
- **WHEN** l'enfant `stations` de `Reseau` déclare `"group": true, "icon": "gare"`, et qu'aucune icône ne s'appelle `gare`
- **THEN** la vérification échoue avec une erreur qui cite `Reseau` et `gare`, située dans l'enfant
