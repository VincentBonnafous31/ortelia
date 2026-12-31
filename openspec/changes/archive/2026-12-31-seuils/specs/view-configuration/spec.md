## ADDED Requirements

### Requirement: Seuils d'une courbe perdus
Appliquer d'autres données à une courbe SHALL retirer ses seuils, avec ses séries et ses lacunes : ils sont ceux de ses mesures. La configuration SHALL l'annoncer comme pour les séries, quand les données ou le genre d'une courbe qui a des seuils changent.

#### Scenario: Autres données
- **WHEN** l'on choisit d'autres données pour une courbe qui a deux seuils
- **THEN** un avertissement dit que ses séries et ses seuils seront perdus, et Appliquer laisse la courbe sans seuil
