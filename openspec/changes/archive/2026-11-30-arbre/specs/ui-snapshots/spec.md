# Spec Delta

## MODIFIED Requirements

### Requirement: Capture de la fenêtre principale
La fenêtre principale SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/annuaire`, avec son contenu fourni par la présentation : en haut, la barre de menus et son menu `Affichage`, puis, à gauche, l'arbre, avec la racine et l'annuaire dépliés et les premières personnes, la séparation, au milieu la table des personnes, ses en-têtes, son tri initial et son filtre vide, la séparation, et à droite le formulaire vide de `Personne`.

#### Scenario: Fenêtre principale conforme
- **WHEN** on rend la fenêtre principale de l'annuaire sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `main_window`

### Requirement: Capture du formulaire
Le formulaire SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/annuaire`. La séparation du split `principal` y est placée aux parts 0,4 et 0,6, et la personne `Dupont` y est sélectionnée par un clic sur sa ligne dans la table : la vue `proprietes` la montre. L'image fait voir la ligne surlignée de `Dupont` dans la table et dans l'arbre, les libellés, les valeurs, la case, la liste, le groupe dans son cadre titré et le séparateur.

#### Scenario: Formulaire conforme
- **WHEN** on rend la fenêtre de l'annuaire dont la table a `Dupont` pour sélection et dont le formulaire le montre, sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `form`

### Requirement: Capture de l'annuaire en anglais
L'annuaire en anglais SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/annuaire`, dans l'état de la capture du formulaire (Marie Dupont sélectionnée), puis après l'intention de passer à `en`. L'image fait voir le menu `View`, les nœuds `Root` et `Directory`, les en-têtes et les libellés anglais, la taille avec un point décimal, la date d'inscription au format anglais par défaut, la situation en anglais et l'indication `Filter` du filtre.

#### Scenario: Annuaire en anglais conforme
- **WHEN** on rend la fenêtre de l'annuaire passé à `en`, sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `main_window_en`
