## MODIFIED Requirements

### Requirement: Capture de la configuration d'une vue
La configuration d'une vue SHALL avoir un test de capture, rendu par la fenêtre principale en mode design d'une copie de l'annuaire sans source, dont la fenêtre n'a que la table, après l'ajout d'une vue à sa droite : l'image fait voir les bandeaux des vues, et dans la vue ajoutée les genres, les données, le fichier nouveau proposé, la sélection partagée, l'identifiant, les actions et leurs cases, et les boutons.

#### Scenario: Configuration d'une vue inchangée
- **WHEN** on exécute les tests de capture sous Linux
- **THEN** l'image est identique à la référence, aux tolérances près
