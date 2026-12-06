## ADDED Requirements

### Requirement: Icône d'un nœud
Chaque ligne de l'arbre SHALL fournir l'icône de son objet et ses décorations (voir `icons`), calculées à la lecture des lignes visibles, avec les valeurs de la révision courante du document, comme le libellé. Une ligne dont l'objet n'a ni icône ni décoration n'en fournit pas.

#### Scenario: Icônes de l'annuaire
- **WHEN** la présentation est créée, sans interface et sans état de session, pour `examples/annuaire`
- **THEN** la ligne `Racine` n'a pas d'icône, la ligne `Annuaire` a l'icône `annuaire`, et la ligne `Dupont` l'icône `personne`

#### Scenario: Icône à jour
- **WHEN** dans l'éditeur de modèles, la ligne `Attribut prenom : String` a l'icône `attribut` sans décoration, puis une transaction du document met sa borne supérieure à -1
- **THEN** à la lecture suivante des lignes, la ligne a l'icône `attribut`, décorée de `multiple`

## MODIFIED Requirements

### Requirement: Affichage du view-model de l'arbre
L'interface SHALL afficher chaque ligne fournie par la présentation : en retrait selon sa profondeur, un triangle pour un nœud dépliable, qui indique s'il est déplié (`⏷`) ou replié (`⏵`), puis l'icône de la ligne et ses décorations s'il y en a, puis son libellé. Une ligne sans icône SHALL NOT réserver de place pour elle. Elle SHALL NOT calculer les enfants, les libellés ni les icônes.

#### Scenario: Arbre de l'annuaire affiché
- **WHEN** dans un test sans écran, l'application de `examples/annuaire` dessine une image
- **THEN** les lignes `Racine`, `Annuaire` et `Dupont` sont présentes dans l'arbre, `Dupont` plus en retrait que `Annuaire`, lui-même plus en retrait que `Racine`, et les triangles de `Racine` et `Annuaire` indiquent qu'ils sont dépliés

#### Scenario: Icônes affichées
- **WHEN** dans un test sans écran, l'application de `examples/annuaire` dessine une image
- **THEN** les lignes `Annuaire` et `Dupont` de l'arbre contiennent chacune une image, à gauche de leur libellé, et la ligne `Racine` n'en contient pas
