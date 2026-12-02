## MODIFIED Requirements

### Requirement: Enfants déclarés par la présentation
Les enfants d'un nœud SHALL être les objets des références que déclare le `tree` de la classe la plus proche, la classe de son objet elle-même puis ses classes mères, qui déclare un arbre (voir `class-presentations`) : les références dans l'ordre déclaré, et les objets de chaque référence dans l'ordre de sa liste. Une liste vide de références fait du nœud une feuille.

#### Scenario: Personnes de l'annuaire
- **WHEN** la présentation de `Annuaire` déclare `"tree": { "children": [ { "reference": "personnes" } ] }`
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

### Requirement: Enfants déduits du modèle
Si ni la classe d'un objet ni aucune de ses classes mères ne déclare de `tree`, les enfants de son nœud SHALL être les objets de toutes les références de contenance de sa classe, celles des classes mères d'abord, dans l'ordre du modèle.

#### Scenario: Annuaire sans présentations de Racine et Annuaire
- **WHEN** une copie de l'annuaire n'a pas de présentation pour `Racine` ni pour `Annuaire`, et que sa vue `arbre` a deux niveaux dépliés
- **THEN** l'arbre est le même que celui de l'annuaire : `Racine`, `Annuaire`, puis les dix personnes

#### Scenario: Références héritées d'abord
- **WHEN** dans une application du modèle du réseau sans présentation, une station a des équipements et des interventions
- **THEN** sous le nœud de la station, les équipements viennent avant les interventions, dans l'ordre du modèle

#### Scenario: Présentation sans arbre
- **WHEN** une copie de l'annuaire déclare pour `Annuaire` une présentation qui n'a qu'un libellé
- **THEN** les enfants du nœud `Annuaire` sont les dix personnes de sa référence `personnes`
