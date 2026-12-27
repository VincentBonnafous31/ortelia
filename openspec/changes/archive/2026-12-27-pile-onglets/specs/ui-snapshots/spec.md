## ADDED Requirements

### Requirement: Capture d'une pile d'onglets
Une capture d'image SHALL montrer la fenêtre de l'annuaire dont la table et le formulaire sont les onglets d'une pile, à droite de l'arbre.

#### Scenario: Pile capturée
- **WHEN** la capture `tab_stack` est comparée à sa référence sous Linux
- **THEN** elle montre les deux titres, celui de la table étant courant, et la table sous eux
