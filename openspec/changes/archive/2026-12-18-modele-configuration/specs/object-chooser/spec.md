# Spec Delta

## MODIFIED Requirements

### Requirement: Enfants d'une ligne de l'arbre de choix
Les enfants d'une ligne SHALL suivre l'arbre (`tree`) de la classe de son objet dans le jeu du sélecteur (voir `class-presentations`) : pour chaque enfant déclaré, dans l'ordre, les objets atteints par son chemin (`path`), à travers des références simples, contenantes ou non, puis le dernier maillon, dans l'ordre de sa liste. Un maillon vide ou non résolu n'atteint rien. Sans arbre déclaré, les enfants sont ceux de `tree-view`.

#### Scenario: Propriétés d'une classe
- **WHEN** l'arbre de `Class` du jeu du sélecteur déclare les enfants `attributes` puis `references`, et que la boîte montre la classe `Class` du métamodèle
- **THEN** les enfants de la racine sont ses attributs `name`, `abstract` et `qualified`, puis ses références `superClass`, `attributes`, `references` et `constraints`

#### Scenario: Cible d'une référence non contenante
- **WHEN** l'arbre de `Reference` du jeu déclare l'enfant `{ "path": "type" }`, et que la boîte montre la référence `superClass` de `Class`
- **THEN** l'enfant de la ligne `superClass` est la classe `Class`
