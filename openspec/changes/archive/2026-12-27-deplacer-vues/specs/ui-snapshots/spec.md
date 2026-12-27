## ADDED Requirements

### Requirement: Capture d'une vue déplacée
Une capture d'image SHALL montrer la fenêtre principale de l'annuaire en mode design, la vue `proprietes` étant tenue par son bandeau près du bord bas de l'arbre.

#### Scenario: Marque capturée
- **WHEN** la capture `design_view_moved` est comparée à sa référence sous Linux
- **THEN** elle montre la moitié basse de l'arbre teintée, et la vue tenue atténuée
