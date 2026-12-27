## MODIFIED Requirements

### Requirement: Disposition fixe
La structure de la disposition SHALL être celle de `app.json` : l'interface SHALL NOT afficher d'autres onglets que ceux des piles déclarées (voir `tab-stacks`), ni de barre de titre de vue hors du mode design ; hors de ce mode, une vue SHALL NOT pouvoir être déplacée par glisser-déposer. Seules les séparations des splits bougent, et seul l'onglet courant d'une pile change. En mode design, le menu de la disposition et les vues déposées ailleurs changent `app.json` (voir `layout-editor`), et la structure suit.

#### Scenario: Pas d'onglets
- **WHEN** dans un test sans écran, l'application de `examples/annuaire` dessine une image
- **THEN** aucun onglet ni aucun bouton portant le nom d'une vue n'est présent

#### Scenario: Vue glissée
- **WHEN** dans un test sans écran, on glisse le pointeur depuis le milieu de la vue formulaire `proprietes` jusqu'au bord gauche de la fenêtre de l'annuaire
- **THEN** l'arbre reste à gauche, la table des personnes garde sa place et sa largeur, et l'interface n'émet aucune intention de déplacement de séparation

#### Scenario: Titre glissé hors du mode design
- **WHEN** dans un test sans écran, la table et le formulaire étant en onglets, hors du mode design, on glisse le titre `personnes` jusque sur l'arbre
- **THEN** l'interface n'émet aucune intention
