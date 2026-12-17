## ADDED Requirements

### Requirement: Fichier d'une entrée d'une source à plusieurs fichiers
Le libellé de la ligne de l'arbre d'un objet qui tient l'entrée d'un fichier d'une source à plusieurs fichiers (une source `ModelImports`, voir `imported-models`) SHALL être suivi d'une espace et du nom du fichier entre parenthèses, tel qu'il est écrit dans l'import qui l'a fait charger : `Modèle (ortelia:metamodel)`, `Modèle (rh.model.json)`. La même règle SHALL valoir dans l'arbre d'une boîte de choix.

#### Scenario: Métamodèle importé dans l'arbre
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `editor.model.json`, et que l'on déplie le nœud `Modèles importés`
- **THEN** il a pour enfant la ligne `Modèle (ortelia:metamodel)`, avec l'icône du modèle
