# Spec Delta

## MODIFIED Requirements

### Requirement: Menu « Fichier »
Sans `window.menu`, la barre de menus SHALL avoir, avant « Affichage », le menu « Fichier » : « Enregistrer » (action `SaveAll`, Ctrl+S), grisé sans modification non enregistrée, puis « Quitter » (action `Quit`) (voir `menus`). « Enregistrer » ou Ctrl+S SHALL émettre l'intention Enregistrer ; « Quitter », la demande de fermeture (voir `unsaved-changes`). Un clic sur une entrée SHALL fermer le menu.

#### Scenario: Menu de l'annuaire
- **WHEN** l'annuaire est ouvert en français, sans interface
- **THEN** la présentation fournit les menus `Fichier` puis `Affichage`, et le menu `Fichier` a les entrées `Enregistrer`, grisée, et `Quitter`

#### Scenario: Ctrl+S
- **WHEN** dans un test sans écran de l'annuaire, le prénom de `Dupont` est modifié et appliqué, puis on tape Ctrl+S
- **THEN** l'interface émet l'intention Enregistrer

#### Scenario: Clic sur Enregistrer
- **WHEN** dans un test sans écran de l'annuaire modifié, on ouvre `Fichier` et qu'on clique sur `Enregistrer`
- **THEN** l'interface émet l'intention Enregistrer et le menu se ferme

#### Scenario: Enregistrer déclaré par l'éditeur
- **WHEN** dans un test sans écran de l'éditeur de modèles, dont la barre de menus est déclarée, le nom d'une classe est modifié et appliqué, puis on tape Ctrl+S
- **THEN** l'interface émet l'intention Enregistrer
