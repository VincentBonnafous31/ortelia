## ADDED Requirements

### Requirement: Captures de l'éditeur avec un modèle modifié
L'éditeur de modèles avec un modèle modifié SHALL avoir deux tests de capture, rendus par l'application egui complète ouverte sur `examples/model-editor`, après le renommage de la classe `Personne` en `Individu`, appliqué : l'un fait voir l'astérisque devant la ligne du modèle dans l'arbre ; l'autre, après l'ouverture du menu `Fichier`, le menu avec ses entrées actives, leurs raccourcis et ses séparateurs (le menu ouvert couvre le haut de l'arbre, d'où deux images).

#### Scenario: Éditeur avec un modèle modifié conforme
- **WHEN** on rend la fenêtre de l'éditeur au modèle modifié sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_modified_source`

#### Scenario: Menu Fichier de l'éditeur conforme
- **WHEN** on rend la même fenêtre, le menu `Fichier` ouvert, sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_file_menu`
