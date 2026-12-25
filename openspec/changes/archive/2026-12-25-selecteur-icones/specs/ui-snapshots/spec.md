# Spec Delta

## ADDED Requirements

### Requirement: Capture de la boîte d'images
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration d'une copie de l'annuaire dont le dossier `icons` a reçu quelques images de plus, la section icône de `Personne` sélectionnée et la boîte de son icône par défaut ouverte. L'image fait voir plusieurs cases avec leur image et leur nom, celle de la valeur actuelle en surbrillance, le filtre et les boutons.

#### Scenario: Boîte d'images conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_image_chooser`
