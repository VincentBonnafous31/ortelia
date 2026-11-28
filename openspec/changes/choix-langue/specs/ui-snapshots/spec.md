# Spec Delta

## MODIFIED Requirements

### Requirement: Capture de la fenêtre principale
La fenêtre principale SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/annuaire`, avec son contenu fourni par la présentation : en haut, la barre de menus et son menu `Affichage`, puis le split de l'annuaire, avec à gauche la table des personnes, ses en-têtes, son tri initial et son filtre vide, la séparation, et à droite le formulaire vide de `Personne`.

#### Scenario: Fenêtre principale conforme
- **WHEN** on rend la fenêtre principale de l'annuaire sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `main_window`

## ADDED Requirements

### Requirement: Capture de l'annuaire en anglais
L'annuaire en anglais SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/annuaire`, dans l'état de la capture du formulaire (formulaire à 60 % de la largeur, Marie Dupont sélectionnée), puis après l'intention de passer à `en`. L'image fait voir le menu `View`, les en-têtes et les libellés anglais, la taille avec un point décimal, la date d'inscription au format anglais par défaut, la situation en anglais et l'indication `Filter` du filtre.

#### Scenario: Annuaire en anglais conforme
- **WHEN** on rend la fenêtre de l'annuaire passé à `en`, sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `main_window_en`
