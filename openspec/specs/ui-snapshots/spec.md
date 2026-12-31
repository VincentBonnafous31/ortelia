# ui-snapshots Specification

## Purpose

Vérifier le rendu réel de l'interface en comparant l'image rendue à une image de référence versionnée, sur une plateforme de rendu unique et reproductible, avec des images de référence que l'on peut régénérer sur le poste de développement.

## Requirements

### Requirement: Comparaison du rendu à une image de référence
Un test de capture SHALL rendre une image de l'interface, à une taille, une échelle et un thème fixés par le test, puis la comparer à une image de référence PNG versionnée dans le dépôt. Il MUST échouer quand le nombre de pixels qui dépassent le seuil de tolérance par pixel est supérieur au nombre de pixels fautifs tolérés, avec un message qui donne ce nombre.

#### Scenario: Rendu conforme
- **WHEN** un test de capture rend une image identique à sa référence
- **THEN** le test réussit

#### Scenario: Rendu différent
- **WHEN** on compare un rendu de la fenêtre principale avec un autre texte central à une référence rendue avec le texte d'origine
- **THEN** la comparaison échoue, et donne un nombre de pixels fautifs supérieur à zéro

### Requirement: Tolérances réglées en un seul endroit
Le seuil de tolérance par pixel et le nombre de pixels fautifs tolérés SHALL être réglés dans un seul fichier, à la racine du dépôt, avec une valeur par système d'exploitation au besoin. Le nombre de pixels fautifs tolérés MUST NOT dépasser 10, pour qu'un trait d'un pixel déplacé ou une petite icône mal rendue fasse échouer le test.

#### Scenario: Tolérances lues à la racine
- **WHEN** on lit le fichier des tolérances à la racine du dépôt
- **THEN** il donne le seuil par pixel et le nombre de pixels fautifs tolérés, et ce nombre ne dépasse 10 pour aucun système

### Requirement: Plateforme de rendu unique
Les tests de capture SHALL être comparés sur une seule plateforme de rendu : Linux, avec le rendu logiciel lavapipe. Sur les autres systèmes, ils MUST être signalés comme ignorés, avec leur raison, sans faire échouer les tests. Une référence produite sur le poste de développement, dans WSL2, MUST être acceptée par la CI.

#### Scenario: Système autre que Linux
- **WHEN** on lance les tests du workspace sous Windows
- **THEN** les tests de capture sont signalés comme ignorés, et les autres tests s'exécutent normalement

#### Scenario: Référence produite dans WSL2
- **WHEN** une image de référence produite dans WSL2 est versionnée, puis que la CI s'exécute
- **THEN** le test de capture correspondant réussit dans la CI

### Requirement: Capture de la fenêtre principale
La fenêtre principale SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `test-data/annuaire`, avec son contenu fourni par la présentation : en haut, la barre de menus et son menu `Affichage`, puis, à gauche, l'arbre, avec la racine et l'annuaire dépliés et les premières personnes, leurs icônes devant les libellés de l'annuaire et des personnes, la séparation, au milieu la table des personnes, son bandeau et son filtre vide, ses en-têtes et son tri initial, la séparation, et à droite le bandeau vide et le formulaire vide de `Personne`.

#### Scenario: Fenêtre principale conforme
- **WHEN** on rend la fenêtre principale de l'annuaire sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `main_window`

### Requirement: Capture de la boîte d'erreur d'ouverture
La boîte d'erreur d'une application qui ne s'ouvre pas SHALL avoir un test de capture, rendu par l'application egui complète, avec des erreurs fixées par le test.

#### Scenario: Boîte d'erreur conforme
- **WHEN** on rend la fenêtre d'une application dont l'ouverture a échoué avec deux erreurs, sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `open_error`

### Requirement: Capture du formulaire
Le formulaire SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `test-data/annuaire`. La séparation du split `principal` y est placée aux parts 0,4 et 0,6, et la personne `Dupont` y est sélectionnée par un clic sur sa ligne dans la table : la vue `proprietes` la montre. L'image fait voir la ligne surlignée de `Dupont` dans la table et dans l'arbre, le bandeau avec l'icône de la personne et le libellé `Dupont`, les libellés, les valeurs, la case, la liste, le groupe dans son cadre titré et le séparateur.

#### Scenario: Formulaire conforme
- **WHEN** on rend la fenêtre de l'annuaire dont la table a `Dupont` pour sélection et dont le formulaire le montre, sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `form`

### Requirement: Capture de l'annuaire en anglais
L'annuaire en anglais SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `test-data/annuaire`, dans l'état de la capture du formulaire (Marie Dupont sélectionnée), puis après l'intention de passer à `en`. L'image fait voir le menu `View`, les nœuds `Root` et `Directory`, les en-têtes et les libellés anglais, la taille avec un point décimal, la date d'inscription au format anglais par défaut, la situation en anglais et l'indication `Filter` du filtre.

#### Scenario: Annuaire en anglais conforme
- **WHEN** on rend la fenêtre de l'annuaire passé à `en`, sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `main_window_en`

### Requirement: Capture de la boîte des modifications non appliquées
La boîte des modifications non appliquées SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `test-data/annuaire`, dans l'état de la capture du formulaire, après la saisie de `Anne` dans le champ `Prénom` et un clic sur la ligne de `Martin`.

#### Scenario: Boîte des modifications non appliquées conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `unapplied_changes`

### Requirement: Capture du calendrier
Le calendrier SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `test-data/annuaire`, dans l'état de la capture du formulaire, après un clic sur le bouton du calendrier du champ `date_naissance` : l'image fait voir mars 1985, les en-têtes des jours, le 12 marqué, les boutons et les listes du mois et de l'année.

#### Scenario: Calendrier conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `date_picker`

### Requirement: Capture de la boîte des modifications non enregistrées
La boîte des modifications non enregistrées SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `test-data/annuaire`, dans l'état de la capture du formulaire, après le prénom de `Dupont` changé en `Anne` et appliqué, puis une demande de fermeture : l'image fait voir le titre de la boîte, son texte et ses trois boutons.

#### Scenario: Boîte des modifications non enregistrées conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `unsaved_changes`

### Requirement: Capture de la boîte de confirmation d'une suppression
La boîte de confirmation d'une suppression SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `test-data/annuaire`, après un clic sur la ligne de `Dupont` dans la table puis Suppr : l'image fait voir le titre de la boîte, son texte et ses deux boutons.

#### Scenario: Boîte de confirmation conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `delete_confirmation`

### Requirement: Capture du menu contextuel de l'arbre
Le menu contextuel de l'arbre SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `test-data/annuaire`, après un clic droit sur la ligne `Annuaire` de l'arbre : l'image fait voir la ligne sélectionnée et le menu, avec son entrée `Ajouter une personne` et son raccourci.

#### Scenario: Menu contextuel conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `tree_context_menu`

### Requirement: Capture de l'éditeur de modèles
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète de l'éditeur de modèles, après un clic sur le triangle du nœud `Classe : Annuaire`, qui le déplie, puis un clic sur le nœud `Référence personnes : Personne` : l'image fait voir les icônes et les libellés de l'arbre, la décoration `*` de la référence, le bandeau du formulaire avec l'icône et le libellé de la référence, et le formulaire de la référence, avec sa borne supérieure montrée `*`.

#### Scenario: Éditeur conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor`

### Requirement: Capture de l'éditeur de modèles en thème clair
L'éditeur de modèles SHALL avoir un test de capture en thème clair, dans le même état que la capture `model_editor`, pour vérifier que les icônes restent lisibles sur un fond clair. C'est la seule capture en thème clair.

#### Scenario: Éditeur en thème clair conforme
- **WHEN** on rend cette fenêtre en thème clair sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_light`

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

### Requirement: Capture des modèles importés
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de `test-data` dont la source `modele` lit `editor.model.json`. On déplie le nœud `Modèles importés`, puis on sélectionne la référence `model` de `Workspace`. L'image fait voir le nœud et la ligne `Modèle (ortelia:metamodel)`, et le formulaire de la référence, dont la liste du champ `Type` montre `Classe : Model`.

#### Scenario: Modèles importés conformes
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_imports`

### Requirement: Capture de la fenêtre de design
Le mode design SHALL avoir un test de capture, rendu par l'application egui complète de l'annuaire, entrée en mode design : l'image fait voir la fenêtre de design dessinée intégrée à la fenêtre principale (test sans fenêtre native), avec son titre, la barre de menus et l'arbre de l'éditeur de modèles ouvert sur `annuaire.model.json`.

#### Scenario: Fenêtre de design capturée
- **WHEN** le test de capture du mode design s'exécute sous Linux avec lavapipe
- **THEN** l'image rendue est comparée à sa référence versionnée

### Requirement: Capture d'un aperçu figé
Une capture SHALL montrer la fenêtre principale de l'annuaire dont l'aperçu est figé, avec le texte « Aperçu non à jour » dans la barre d'état et la boîte de ses raisons.

#### Scenario: Capture comparée
- **WHEN** le test de capture s'exécute sous Linux, `prenom` étant supprimé dans la fenêtre de design et la boîte des raisons ouverte
- **THEN** le rendu est identique à l'image de référence, dans les tolérances

### Requirement: Capture du formulaire d'une table
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration et le modèle de l'annuaire. On sélectionne la présentation de `Personne` et son onglet « Table », puis une de ses colonnes, à qui l'on donne une icône selon des conditions. L'image fait voir les titres des onglets, la case de la section, les colonnes en table, sous leurs en-têtes, puis le détail de la colonne sélectionnée.

#### Scenario: Formulaire de table conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_table_form`

### Requirement: Capture de la boîte d'erreur d'une application réparable
La boîte d'erreur d'une application réparable SHALL avoir un test de capture, rendu par l'application egui complète, avec ses deux boutons.

#### Scenario: Boîte avec réparation conforme
- **WHEN** on rend la fenêtre d'une copie de l'annuaire dont la classe racine a été renommée dans le modèle, sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `open_error_repair`

### Requirement: Capture du formulaire des libellés
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration et le modèle de l'annuaire, le nœud « Libellés » sélectionné. L'image fait voir la table des langues, puis celle des libellés avec ses boutons, son filtre, une colonne par langue et une ligne sélectionnée.

#### Scenario: Formulaire des libellés conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_labels`

### Requirement: Capture de la boîte de création
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration et le modèle de l'annuaire, l'action `ajouter-personne` sélectionnée et la boîte « Nouveau texte » ouverte. L'image fait voir la clé, un champ par langue, et derrière la boîte le bouton de création du champ `Libellé`.

#### Scenario: Boîte de création conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_new_text`

### Requirement: Capture de la boîte de synchronisation
La fenêtre de design SHALL avoir un test de capture de la boîte de synchronisation, ouverte sur l'annuaire avec un élément sans libellé, un libellé sans élément et un texte inutilisé.

#### Scenario: Boîte de synchronisation conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_sync_labels`

### Requirement: Capture de la boîte d'images
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration d'une copie de l'annuaire dont le dossier `icons` a reçu quelques images de plus, la présentation de `Personne` sélectionnée et la boîte de son icône par défaut ouverte. L'image fait voir plusieurs cases avec leur image et leur nom, celle de la valeur actuelle en surbrillance, le filtre et les boutons.

#### Scenario: Boîte d'images conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_image_chooser`

### Requirement: Capture de la bibliothèque d'icônes
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration d'une copie de l'annuaire, la boîte d'images de l'icône par défaut de `Personne` montrant son onglet « Bibliothèque », une couleur et un fond étant choisis. L'image fait voir plusieurs rangées d'icônes de cette couleur sur ce fond, avec leur nom, les onglets, le filtre, la liste des thèmes, les couleurs, les fonds et la provenance.

#### Scenario: Bibliothèque conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_icon_library`

### Requirement: Capture d'une table à icônes
La table SHALL avoir un test de capture de ses icônes, rendu par l'application egui complète ouverte sur une copie de l'annuaire dont la colonne `nom` montre l'icône de l'objet, la colonne `situation` une icône selon la situation, absente de certaines lignes, et la colonne `contact_autorise` une icône à la place de sa valeur. L'image fait voir les icônes alignées dans chaque colonne, les textes alignés à côté d'elles, et une ligne sélectionnée.

#### Scenario: Table à icônes conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `table_icons`

### Requirement: Capture de la table des icônes
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration d'une copie de l'annuaire qui déclare quelques icônes de plus, le nœud `Icônes` sélectionné. L'image fait voir l'arbre avec ce seul nœud pour les icônes, et la table avec l'image, l'identifiant et le fichier de chacune, une ligne étant sélectionnée.

#### Scenario: Table des icônes conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_icons`

### Requirement: Capture d'un formulaire à onglets
La fenêtre principale SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de l'annuaire dont le formulaire de `Personne` a deux onglets. Une personne est montrée, son nom effacé dans le premier onglet, le second étant courant. L'image fait voir les deux titres, la marque d'erreur du premier, et les champs du second.

#### Scenario: Onglets conformes
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `form_tabs`

### Requirement: Capture d'un contenu en arbre
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de l'annuaire, l'onglet « Formulaire » de `Présentation : Personne` étant courant et un champ d'un groupe sélectionné. L'image fait voir les boutons, les nœuds avec leur icône et leur retrait, la ligne sélectionnée et le début de ses réglages.

#### Scenario: Arbre conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_form_elements`

### Requirement: Capture d'un déplacement à la souris
Une capture SHALL montrer l'arbre des éléments d'un formulaire pendant un geste : la ligne glissée atténuée et le trait de la place.

#### Scenario: Trait dans un groupe
- **WHEN** le test de capture tient un champ entre deux champs d'un groupe
- **THEN** l'image est comparée à sa référence, le trait commençant au retrait des champs du groupe

### Requirement: Capture de la table des présentations
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de l'annuaire, le nœud `Présentations` étant sélectionné : l'image fait voir la table des classes seule, et les présentations sous leur nœud dans l'arbre.

#### Scenario: Table des présentations inchangée
- **WHEN** on exécute les tests de capture sous Linux
- **THEN** l'image est identique à la référence, aux tolérances près

### Requirement: Capture du menu de la disposition
Le menu de la disposition SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de l'annuaire en mode design, le sous-menu « Ajouter une vue » de la vue `personnes` étant ouvert et cette vue entourée.

#### Scenario: Menu de la disposition inchangé
- **WHEN** on exécute les tests de capture sous Linux
- **THEN** l'image est identique à la référence, aux tolérances près

### Requirement: Capture de la configuration d'une vue
La configuration d'une vue SHALL avoir un test de capture, rendu par la fenêtre principale en mode design d'une copie de l'annuaire sans source, dont la fenêtre n'a que la table, après l'ajout d'une vue à sa droite : l'image fait voir les bandeaux des vues, et dans la vue ajoutée les genres, les données, le fichier nouveau proposé, la sélection partagée, l'identifiant, les actions et leurs cases, et les boutons.

#### Scenario: Configuration d'une vue inchangée
- **WHEN** on exécute les tests de capture sous Linux
- **THEN** l'image est identique à la référence, aux tolérances près

### Requirement: Capture d'une pile d'onglets
Une capture d'image SHALL montrer la fenêtre de l'annuaire dont la table et le formulaire sont les onglets d'une pile, à droite de l'arbre.

#### Scenario: Pile capturée
- **WHEN** la capture `tab_stack` est comparée à sa référence sous Linux
- **THEN** elle montre les deux titres, celui de la table étant courant, et la table sous eux

### Requirement: Capture d'une vue déplacée
Une capture d'image SHALL montrer la fenêtre principale de l'annuaire en mode design, la vue `proprietes` étant tenue par son bandeau près du bord bas de l'arbre.

#### Scenario: Marque capturée
- **WHEN** la capture `design_view_moved` est comparée à sa référence sous Linux
- **THEN** elle montre la moitié basse de l'arbre teintée, et la vue tenue atténuée

### Requirement: Capture de la table des actions
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de l'annuaire, le nœud `Actions` et la ligne de `ajouter-personne` étant sélectionnés.

#### Scenario: Table des actions inchangée
- **WHEN** on exécute les tests de capture sous Linux
- **THEN** l'image est identique à la référence, aux tolérances près

### Requirement: Capture de la barre de menus éditée
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de l'annuaire, la fenêtre étant sélectionnée, la barre par défaut écrite et son premier menu sélectionné.

#### Scenario: Barre éditée inchangée
- **WHEN** on exécute les tests de capture sous Linux
- **THEN** l'image est identique à la référence, aux tolérances près

### Requirement: Capture d'un menu contextuel
Le menu contextuel de l'arbre de l'éditeur SHALL avoir un test de capture, rendu par l'application egui complète de l'éditeur de modèles, après un clic droit sur le nœud `Classe : Personne` : l'image fait voir ses trois créations, le séparateur et `Supprimer`.

#### Scenario: Menu conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_menu`

### Requirement: Capture de la boîte de création d'un modèle
La fenêtre de design SHALL avoir un test de capture de la boîte de création d'un modèle, ouverte sur un fichier du réseau auquel on a ajouté une liste de textes et une clé jamais renseignée.

#### Scenario: Boîte de création d'un modèle conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_import_model`

### Requirement: Capture d'une table à styles
Une capture SHALL montrer une vue table dont des lignes et une colonne ont des styles : fond coloré, gras, italique, souligné, barré et chasse fixe, avec une ligne sélectionnée. Une autre SHALL montrer la même en thème clair.

#### Scenario: Rendu des styles
- **WHEN** le test de capture dessine cette table dans les deux thèmes
- **THEN** les images sont celles de référence

### Requirement: Capture du nœud des unités
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration d'une copie de l'annuaire qui déclare une grandeur et des unités affichées, le nœud `Unités` sélectionné. L'image fait voir la grandeur sélectionnée, ses unités, et l'onglet des unités affichées.

#### Scenario: Nœud des unités conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_units`
