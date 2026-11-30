## MODIFIED Requirements

### Requirement: Capture de la fenêtre principale
La fenêtre principale SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/annuaire`, avec son contenu fourni par la présentation : en haut, la barre de menus et son menu `Affichage`, puis, à gauche, l'arbre, avec la racine et l'annuaire dépliés et les premières personnes, la séparation, au milieu la table des personnes, son bandeau et son filtre vide, ses en-têtes et son tri initial, la séparation, et à droite le formulaire vide de `Personne`.

#### Scenario: Fenêtre principale conforme
- **WHEN** on rend la fenêtre principale de l'annuaire sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `main_window`

## ADDED Requirements

### Requirement: Capture de la boîte de confirmation d'une suppression
La boîte de confirmation d'une suppression SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/annuaire`, après un clic sur la ligne de `Dupont` dans la table puis Suppr : l'image fait voir le titre de la boîte, son texte et ses deux boutons.

#### Scenario: Boîte de confirmation conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `delete_confirmation`

### Requirement: Capture du menu contextuel de l'arbre
Le menu contextuel de l'arbre SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/annuaire`, après un clic droit sur la ligne `Annuaire` de l'arbre : l'image fait voir la ligne sélectionnée et le menu, avec son entrée `Ajouter une personne` et son raccourci.

#### Scenario: Menu contextuel conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `tree_context_menu`
