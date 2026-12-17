## ADDED Requirements

### Requirement: Capture de la fenêtre de design
Le mode design SHALL avoir un test de capture, rendu par l'application egui complète de l'annuaire, entrée en mode design : l'image fait voir la fenêtre de design dessinée intégrée à la fenêtre principale (test sans fenêtre native), avec son titre, la barre de menus et l'arbre de l'éditeur de modèles ouvert sur `annuaire.model.json`.

#### Scenario: Fenêtre de design capturée
- **WHEN** le test de capture du mode design s'exécute sous Linux avec lavapipe
- **THEN** l'image rendue est comparée à sa référence versionnée

## MODIFIED Requirements

### Requirement: Capture de l'éditeur de modèles
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète de l'éditeur de modèles, après un clic sur le triangle du nœud `Classe : Annuaire`, qui le déplie, puis un clic sur le nœud `Référence personnes : Personne` : l'image fait voir les icônes et les libellés de l'arbre, la décoration `*` de la référence, le bandeau du formulaire avec l'icône et le libellé de la référence, et le formulaire de la référence, avec sa borne supérieure montrée `*`.

#### Scenario: Éditeur conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor`

### Requirement: Capture de la liste des cibles d'une référence
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète de l'éditeur de modèles, après la sélection de l'attribut `taille` de `Personne` et un clic sur la liste de son champ `Type` : l'image fait voir la liste ouverte, avec l'icône et le libellé de chaque candidat, et celui de la valeur courante, `Type de base : Float`, marqué choisi.

#### Scenario: Liste des cibles conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_reference_list`

### Requirement: Capture de la boîte de suppression d'un objet désigné
La boîte de confirmation de la suppression d'un objet désigné SHALL avoir un test de capture, rendu par l'application egui complète de l'éditeur de modèles, après la sélection de `Classe : Personne` dans l'arbre puis le choix de l'action de suppression dans son menu contextuel : l'image fait voir le titre de la boîte, la question, l'annonce, la ligne de la référence `personnes` et les trois boutons.

#### Scenario: Boîte de suppression d'un objet désigné conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_delete_designated`

### Requirement: Capture de l'éditeur avec un problème de validation
L'éditeur de modèles avec un problème de validation SHALL avoir un test de capture, rendu par l'application egui complète de l'éditeur de modèles, après le renommage de la classe `Personne` en `2Personne`, appliqué : l'image fait voir la marque d'erreur sur les lignes de l'arbre, de la classe à l'espace de travail, le nombre de problèmes et la marque dans le bandeau, le champ `name` encadré de rouge, et le nombre d'erreurs dans la barre d'état.

#### Scenario: Éditeur avec un problème de validation conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_validation`

### Requirement: Capture de l'éditeur avec un avertissement
L'éditeur de modèles SHALL avoir un test de capture, par l'application egui complète de l'éditeur de modèles, après avoir coché `Identifiant` pour l'attribut `prenom` de `Personne`, sélectionné, et appliqué : l'image fait voir la marque d'avertissement de l'attribut à l'espace de travail, le nombre d'avertissements et la marque du bandeau, le champ `Borne inférieure` encadré, et la barre d'état.

#### Scenario: Éditeur avec un avertissement conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_constraint_warning`

### Requirement: Capture d'un sous-menu contextuel
Le sous-menu « Nouveau » du menu contextuel de l'arbre de l'éditeur SHALL avoir un test de capture, rendu par l'application egui complète de l'éditeur de modèles, après un clic droit sur le nœud `Classe : Personne` puis l'ouverture du sous-menu `Nouveau` : l'image fait voir le menu, avec le sous-menu, son indicateur, le séparateur et `Supprimer`, et le sous-menu ouvert à côté, avec ses trois créations.

#### Scenario: Sous-menu conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_submenu`

### Requirement: Captures de l'éditeur avec un modèle modifié
L'éditeur de modèles avec un modèle modifié SHALL avoir deux tests de capture, rendus par l'application egui complète de l'éditeur de modèles, après le renommage de la classe `Personne` en `Individu`, appliqué : l'un fait voir l'astérisque devant la ligne du modèle dans l'arbre ; l'autre, après l'ouverture du menu `Fichier`, le menu avec ses entrées actives, leurs raccourcis et ses séparateurs (le menu ouvert couvre le haut de l'arbre, d'où deux images).

#### Scenario: Éditeur avec un modèle modifié conforme
- **WHEN** on rend la fenêtre de l'éditeur au modèle modifié sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_modified_source`

#### Scenario: Menu Fichier de l'éditeur conforme
- **WHEN** on rend la même fenêtre, le menu `Fichier` ouvert, sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_file_menu`

### Requirement: Capture du formulaire d'un type de donnée
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète de l'éditeur de modèles, après la sélection du type de donnée `TexteLong` de l'annuaire : l'image fait voir le formulaire déclaré du type de donnée, avec le champ `Nom`, la liste `Type de base` qui montre `String`, et le seul groupe `Chaîne` dans son cadre, sans place laissée au groupe `Nombre` masqué.

#### Scenario: Formulaire d'un type de donnée rendu
- **WHEN** le test de capture du formulaire d'un type de donnée s'exécute sous Linux avec lavapipe
- **THEN** l'image concorde avec sa référence `model_editor_data_type`

### Requirement: Capture du formulaire d'une contrainte
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète de l'éditeur de modèles ouvert sur une copie du métamodèle, après la sélection de la contrainte `bornes` : l'image fait voir le formulaire déclaré de la contrainte, puis le champ `Condition` et ses premières lignes en retrait (`Ou`, `Non`, `Valeur renseignée`, `Comparaison`), avec leurs listes des classes, leurs champs et leurs boutons.

#### Scenario: Formulaire d'une contrainte rendu
- **WHEN** le test de capture du formulaire d'une contrainte s'exécute sous Linux avec lavapipe
- **THEN** l'image concorde avec sa référence `model_editor_constraint`

### Requirement: Capture de la boîte de choix d'un chemin
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète de l'éditeur de modèles ouvert sur une copie du métamodèle, après la sélection de la contrainte `facetteMotif` et l'ouverture de la boîte du champ `Chemin` de la ligne `Comparaison` : l'image fait voir la boîte modale, son titre, l'arbre de `DataType` avec la ligne `baseType` dépliée et la ligne `name` sélectionnée, et ses boutons.

#### Scenario: Boîte de choix rendue
- **WHEN** le test de capture de la boîte de choix s'exécute sous Linux avec lavapipe
- **THEN** l'image concorde avec sa référence `model_editor_chooser`

### Requirement: Capture d'une valeur parmi des littéraux
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète de l'éditeur de modèles ouvert sur une copie de l'annuaire dont la classe `Personne` de `annuaire.model.json` a une contrainte de condition `In` de `situation` parmi `MARIE` et `PACSE`, après la sélection de cette contrainte : l'image fait voir la ligne `Valeur parmi`, son chemin, et une case par littéral de `SituationFamiliale`, `MARIE` et `PACSE` cochées.

#### Scenario: Cases des littéraux rendues
- **WHEN** le test de capture d'une valeur parmi des littéraux s'exécute sous Linux avec lavapipe
- **THEN** l'image concorde avec sa référence `model_editor_in_literals`

### Requirement: Capture de la vue des problèmes
L'éditeur de modèles SHALL avoir un test de capture de la vue des problèmes, par l'application egui complète de l'éditeur de modèles. On renomme l'attribut `prenom` de `Personne` en `pré nom`, on applique, on replie la classe `Personne`, puis on clique sur la ligne du problème. L'image fait voir le bouton de suivi actif en haut de l'arbre, l'attribut révélé et sélectionné, la table des problèmes et sa ligne sélectionnée, et le formulaire de l'attribut, son champ `name` encadré.

#### Scenario: Vue des problèmes conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_problems`
