## ADDED Requirements

### Requirement: Objet d'une source simple non supprimable
Une action `Delete` SHALL NOT s'appliquer quand la sélection contient l'objet d'une source dont la cible est une référence simple : comme la racine, cet objet porte tout le fichier de la source, qui ne peut pas être vide.

#### Scenario: Modèle de l'éditeur
- **WHEN** l'arbre de l'éditeur propose une action `Delete` sans `class`, et que le nœud `Modèle`, objet de la source `modele` de cible `/model`, est sélectionné
- **THEN** l'action ne s'applique pas, et le menu contextuel de la ligne propose seulement `Nouveau package`
