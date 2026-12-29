## ADDED Requirements

### Requirement: Création dans un enfant remplacé
Une vue arbre MUST NOT proposer une action qui crée un objet dans une référence déclarée avec `inline` : l'objet créé n'aurait pas de ligne. La vérification échoue alors avec l'erreur d'une création que l'arbre ne montre pas.

#### Scenario: Création d'une station remplacée
- **WHEN** les stations du réseau sont déclarées avec `inline`, et que le menu contextuel de l'arbre propose l'action qui crée une station
- **THEN** la vérification échoue avec une erreur qui cite la vue et l'action

## MODIFIED Requirements

### Requirement: Enfants d'un arbre de la fenêtre
Pour une vue arbre de la fenêtre, chaque enfant d'arbre de son jeu et de ses parents SHALL être un seul maillon, une référence de contenance, sans `class` ni `when` ; `inline` et `group` sont permis (voir `tree-view`). Les autres enfants ne sont permis que dans l'arbre d'une boîte de choix. Sinon, la vérification échoue avec une erreur qui cite la vue, la classe et le chemin.

#### Scenario: Contenance déroulée
- **WHEN** l'arbre d'une vue utilise le jeu par défaut, et que la présentation de `Reseau` y déclare `{ "path": "stations", "inline": true }`, une référence de contenance
- **THEN** la vérification réussit

#### Scenario: Héritage déroulé dans l'arbre de la fenêtre
- **WHEN** l'arbre de la vue `arbre` de l'éditeur utilise le jeu par défaut, et que la présentation de `Class` du jeu par défaut déclare `{ "path": "superClass", "inline": true }`
- **THEN** la vérification échoue avec une erreur qui cite `arbre`, `Class` et `superClass`

#### Scenario: Héritage déroulé dans un jeu de choix
- **WHEN** seul le jeu `choix-propriete`, qu'aucune vue arbre n'utilise, déclare cet enfant
- **THEN** la vérification réussit
