# Spec Delta

## ADDED Requirements

### Requirement: Capture d'un formulaire à onglets
La fenêtre principale SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de l'annuaire dont le formulaire de `Personne` a deux onglets. Une personne est montrée, son nom effacé dans le premier onglet, le second étant courant. L'image fait voir les deux titres, la marque d'erreur du premier, et les champs du second.

#### Scenario: Onglets conformes
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `form_tabs`

## MODIFIED Requirements

### Requirement: Capture du formulaire d'une table
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration et le modèle de l'annuaire. On sélectionne la présentation de `Personne` et son onglet « Table », puis une de ses colonnes, à qui l'on donne une icône selon des conditions. L'image fait voir les titres des onglets, la case de la section, les colonnes en table, sous leurs en-têtes, puis le détail de la colonne sélectionnée.

#### Scenario: Formulaire de table conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_table_form`

### Requirement: Capture de la boîte d'images
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration d'une copie de l'annuaire dont le dossier `icons` a reçu quelques images de plus, la présentation de `Personne` sélectionnée et la boîte de son icône par défaut ouverte. L'image fait voir plusieurs cases avec leur image et leur nom, celle de la valeur actuelle en surbrillance, le filtre et les boutons.

#### Scenario: Boîte d'images conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_image_chooser`
