## ADDED Requirements

### Requirement: Capture de la bibliothèque d'icônes
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration d'une copie de l'annuaire, la boîte d'images de l'icône par défaut de `Personne` montrant son onglet « Bibliothèque », une couleur et un fond étant choisis. L'image fait voir plusieurs rangées d'icônes de cette couleur sur ce fond, avec leur nom, les onglets, le filtre, la liste des thèmes, les couleurs, les fonds et la provenance.

#### Scenario: Bibliothèque conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_icon_library`
