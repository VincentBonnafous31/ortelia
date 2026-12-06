## MODIFIED Requirements

### Requirement: Capture de la fenêtre principale
La fenêtre principale SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/annuaire`, avec son contenu fourni par la présentation : en haut, la barre de menus et son menu `Affichage`, puis, à gauche, l'arbre, avec la racine et l'annuaire dépliés et les premières personnes, leurs icônes devant les libellés de l'annuaire et des personnes, la séparation, au milieu la table des personnes, son bandeau et son filtre vide, ses en-têtes et son tri initial, la séparation, et à droite le bandeau vide et le formulaire vide de `Personne`.

#### Scenario: Fenêtre principale conforme
- **WHEN** on rend la fenêtre principale de l'annuaire sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `main_window`

### Requirement: Capture du formulaire
Le formulaire SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/annuaire`. La séparation du split `principal` y est placée aux parts 0,4 et 0,6, et la personne `Dupont` y est sélectionnée par un clic sur sa ligne dans la table : la vue `proprietes` la montre. L'image fait voir la ligne surlignée de `Dupont` dans la table et dans l'arbre, le bandeau avec l'icône de la personne et le libellé `Dupont`, les libellés, les valeurs, la case, la liste, le groupe dans son cadre titré et le séparateur.

#### Scenario: Formulaire conforme
- **WHEN** on rend la fenêtre de l'annuaire dont la table a `Dupont` pour sélection et dont le formulaire le montre, sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `form`

### Requirement: Capture de l'éditeur de modèles
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/model-editor`, après un clic sur le triangle du nœud `Classe : Annuaire`, qui le déplie, puis un clic sur le nœud `Référence personnes : Personne` : l'image fait voir les icônes et les libellés de l'arbre, la décoration `*` de la référence, le bandeau du formulaire avec l'icône et le libellé de la référence, et le formulaire de la référence, avec sa borne supérieure montrée `*`.

#### Scenario: Éditeur conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor`

## ADDED Requirements

### Requirement: Capture de l'éditeur de modèles en thème clair
L'éditeur de modèles SHALL avoir un test de capture en thème clair, dans le même état que la capture `model_editor`, pour vérifier que les icônes restent lisibles sur un fond clair. C'est la seule capture en thème clair.

#### Scenario: Éditeur en thème clair conforme
- **WHEN** on rend cette fenêtre en thème clair sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_light`
