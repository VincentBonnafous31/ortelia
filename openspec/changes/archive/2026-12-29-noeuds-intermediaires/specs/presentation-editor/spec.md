## ADDED Requirements

### Requirement: Nœud intermédiaire dans la fenêtre de design
La ligne d'un enfant d'arbre SHALL montrer, après son chemin, une case « Nœud intermédiaire », et, quand elle est cochée, l'icône de ce nœud, choisie par son image.

#### Scenario: Case cochée
- **WHEN** dans l'arbre de la présentation d'`Annuaire`, on coche « Nœud intermédiaire » de l'enfant `personnes`, puis que l'on applique
- **THEN** le champ de l'icône paraît, et l'arbre de l'application montre les personnes sous un nœud au libellé de la référence
