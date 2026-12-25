## MODIFIED Requirements

### Requirement: Arbre de la configuration
Sous l'espace de travail, l'arbre SHALL montrer « Application » après le modèle. Sous « Application », il SHALL montrer dans l'ordre les libellés, un seul nœud (voir `label-editor`), les icônes, les sources, les canaux, les actions, les présentations, les jeux de présentations, les sélecteurs, puis la fenêtre. Chaque nœud SHALL avoir un libellé qui dit son genre et ce qui le nomme, en français et en anglais, et une icône.

#### Scenario: Enfants de l'application
- **WHEN** l'annuaire est en mode design, et que l'on déplie `Application : Annuaire des personnes`
- **THEN** son premier enfant est `Libellés`, `Présentation : Personne` vient avant la fenêtre, qui vient en dernier

#### Scenario: Arbre en anglais
- **WHEN** la langue de l'annuaire passe à `en`
- **THEN** le nœud de la présentation de `Personne` est `Presentation: Personne`

### Requirement: Contenus montrés dans un formulaire
Un objet de la configuration SHALL se montrer dans le formulaire de son conteneur, et non dans l'arbre, quand il n'est qu'une partie de ce conteneur : langues, libellés et leurs textes, colonnes d'une grille, cellule, widget et condition d'un élément, descripteurs de propriété, classes choisissables d'un sélecteur, widget d'une vue avec son bandeau et son menu contextuel, barre de menus de la fenêtre, modèle de l'application. Un objet que d'autres désignent SHALL avoir son nœud dans l'arbre, sauf une langue et un texte, que montre le formulaire des libellés.

#### Scenario: Textes d'un libellé
- **WHEN** l'on sélectionne le nœud `Libellés` dans l'annuaire en mode design
- **THEN** son formulaire montre les textes de chaque libellé sur sa ligne, un par langue

#### Scenario: Widget d'une vue
- **WHEN** l'on sélectionne la vue `personnes`
- **THEN** son formulaire montre une ligne `Table`, avec `data` de valeur `/annuaire/personnes`, et sous elle les entrées de son bandeau

### Requirement: Créer et supprimer dans la configuration
Le menu contextuel de l'arbre SHALL proposer dans « Nouveau », pour un objet de la configuration seul sélectionné, une création par référence de contenance montrée dans l'arbre et par classe qu'elle accepte ; les actions et les sources SHALL être rangées dans un sous-menu chacune. Il SHALL proposer « Supprimer », sauf pour l'application.

#### Scenario: Création dans l'application
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`
- **THEN** « Nouveau » propose entre autres une icône, une présentation, et un sous-menu des actions dont `Create` et `Delete` ; « Supprimer » n'y est pas

#### Scenario: Section déjà déclarée
- **WHEN** l'on ouvre le menu contextuel de `Présentation : Personne`, qui a une table
- **THEN** « Nouveau » ne propose pas de table

#### Scenario: Libellé créé
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`, qui a ses libellés
- **THEN** « Nouveau » ne propose ni langue, ni libellé, ni l'objet qui les regroupe : ils se créent dans son formulaire

### Requirement: Chemins de la configuration choisis
Chaque chemin de la configuration, sauf ceux du widget `ContentColumns`, SHALL avoir un bouton de choix, dont la boîte ne rend choisissable que ce que ce champ peut désigner :
- colonne, critère de tri, libellé d'une présentation : un attribut ou une référence non contenante de la classe de la présentation ;
- champ d'un formulaire, descripteur de propriété : un attribut ou une référence de cette classe ;
- enfant d'un arbre : une référence, à travers des références simples ;
- référence d'une action `Create` : une référence de contenance de la classe qui la porte ;
- données d'une table : une liste de contenance depuis la classe racine de l'application ;
- données d'un arbre : la racine, ou une référence simple de contenance ;
- branche d'une source : la racine, ou une référence de contenance.

Hors des conditions, un chemin SHALL aussi pouvoir se saisir au clavier.

#### Scenario: Colonne ajoutée sans saisie
- **WHEN** dans l'annuaire en mode design, on ajoute une ligne aux colonnes de `Personne`, choisit `notes` dans la boîte de son chemin, puis applique
- **THEN** la colonne a le chemin `notes`, et la table de la fenêtre principale la montre

#### Scenario: Données d'une table
- **WHEN** l'on ouvre la boîte des données de la vue `personnes`
- **THEN** la ligne `personnes`, sous `annuaire`, est sélectionnée et choisissable, et la ligne `annuaire` ne l'est pas

#### Scenario: Chemin saisi
- **WHEN** l'on tape `notes` dans le champ `Chemin` d'une colonne, puis applique
- **THEN** la colonne a le chemin `notes`

#### Scenario: Application sans classe racine
- **WHEN** la configuration n'a pas de classe racine
- **THEN** le bouton de choix des données d'une vue est désactivé
