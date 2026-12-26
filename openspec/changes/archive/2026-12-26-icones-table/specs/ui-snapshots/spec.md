## ADDED Requirements

### Requirement: Capture d'une table à icônes
La table SHALL avoir un test de capture de ses icônes, rendu par l'application egui complète ouverte sur une copie de l'annuaire dont la colonne `nom` montre l'icône de l'objet, la colonne `situation` une icône selon la situation, absente de certaines lignes, et la colonne `contact_autorise` une icône à la place de sa valeur. L'image fait voir les icônes alignées dans chaque colonne, les textes alignés à côté d'elles, et une ligne sélectionnée.

#### Scenario: Table à icônes conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `table_icons`

## MODIFIED Requirements

### Requirement: Capture du formulaire d'une table
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration et le modèle de l'annuaire. On sélectionne la table de la présentation de `Personne`, puis une de ses colonnes, à qui l'on donne une icône selon des conditions. L'image fait voir dans l'arbre les enfants de cette présentation, et dans le formulaire les colonnes en table, sous leurs en-têtes, puis le détail de la colonne sélectionnée.

#### Scenario: Formulaire de table conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_table_form`
