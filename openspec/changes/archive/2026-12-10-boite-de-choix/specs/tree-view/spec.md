## MODIFIED Requirements

### Requirement: Enfants déclarés par la présentation
Les enfants d'un nœud SHALL être les objets des références que déclare le `tree` de la classe la plus proche, la classe de son objet elle-même puis ses classes mères, qui déclare un arbre dans le jeu de présentations de la vue ou dans ses parents (voir `class-presentations`) : les références nommées par les chemins (`path`) des enfants, dans l'ordre déclaré, et les objets de chaque référence dans l'ordre de sa liste. Une liste vide d'enfants fait du nœud une feuille.

#### Scenario: Personnes de l'annuaire
- **WHEN** la présentation de `Annuaire` déclare `"tree": { "children": [ { "path": "personnes" } ] }`
- **THEN** les enfants du nœud `Annuaire` sont les dix personnes, dans l'ordre de la liste

#### Scenario: Ordre déclaré
- **WHEN** dans une application du modèle du réseau, la présentation de `Reseau` déclare les enfants `zones` puis `stations`
- **THEN** sous le nœud du réseau, les zones viennent avant les stations

#### Scenario: Feuilles déclarées
- **WHEN** la présentation de `Annuaire` déclare `"tree": { "children": [] }`
- **THEN** le nœud `Annuaire` n'a pas d'enfant

#### Scenario: Arbre hérité malgré une présentation sans arbre
- **WHEN** dans un modèle où `Employe` hérite de `Personne` et a une référence de contenance `badges`, la présentation de `Personne` déclare `"tree": { "children": [] }`, et celle de `Employe` ne déclare qu'un libellé
- **THEN** le nœud d'un employé qui a des badges n'a pas d'enfant

#### Scenario: Arbre d'un jeu nommé
- **WHEN** le jeu `plat` déclare pour `Annuaire` `"tree": { "children": [] }`, et que le widget de la vue `arbre` de l'annuaire déclare `"presentations": "plat"`
- **THEN** le nœud `Annuaire` de cette vue n'a pas d'enfant
