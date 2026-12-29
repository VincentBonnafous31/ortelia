## MODIFIED Requirements

### Requirement: Pile d'onglets dans la fenêtre de design
Une pile d'onglets SHALL avoir dans l'arbre de la fenêtre de design un nœud, avec son icône, ses enfants sous lui et son libellé (`Onglets : fiches`). Une vue, un split et une pile SHALL pouvoir être créés sous la fenêtre sans contenu, sous un split et sous une pile. Le formulaire de chacun SHALL montrer le titre de l'onglet, choisi dans la liste des textes ou créé par le bouton `+`. Celui d'une pile SHALL avoir une case « Montrer l'onglet de l'objet sélectionné » (`followSelection`).

#### Scenario: Pile créée
- **WHEN** dans la fenêtre de design, on crée une pile d'onglets sous un split
- **THEN** elle est sélectionnée, et le menu `Nouveau` propose sous elle une vue, un split et une pile d'onglets

#### Scenario: Titre choisi
- **WHEN** on donne à la vue `personnes`, enfant d'une pile, le titre `annuaire-titre`, puis qu'on applique
- **THEN** l'onglet de la fenêtre principale porte le texte de ce libellé

#### Scenario: Suivi coché
- **WHEN** on coche « Montrer l'onglet de l'objet sélectionné » dans le formulaire d'une pile, puis qu'on applique et qu'on enregistre
- **THEN** la pile suit la sélection dans la fenêtre principale, et `app.json` déclare `"followSelection": true` pour elle
