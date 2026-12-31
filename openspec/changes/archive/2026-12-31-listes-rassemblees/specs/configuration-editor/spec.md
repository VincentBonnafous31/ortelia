## MODIFIED Requirements

### Requirement: Formulaire d'une table
L'onglet « Table » du formulaire d'une présentation SHALL montrer ses colonnes en table (voir `form-contents`), une ligne par colonne, avec les en-têtes « Conteneur », « Chemin », « Largeur », « Alignement », « Format », « Valeur masquée » et « Masquée », et ses critères de tri en table, avec les en-têtes « Conteneur », « Chemin » et « Ordre ». Une ligne SHALL pouvoir être modifiée, ajoutée, retirée et déplacée. Sous la table des colonnes, la fiche de la colonne sélectionnée SHALL montrer tous ses réglages, dont son icône : son genre, « Icône de l'objet » ou « Selon des conditions », et pour ce dernier les mêmes champs qu'une section icône, avec les mêmes boîtes de choix et les mêmes conditions.

#### Scenario: Colonnes de l'annuaire
- **WHEN** l'on sélectionne `Présentation : Personne` et montre son onglet « Table »
- **THEN** sa table des colonnes a une ligne par colonne déclarée dans `app.json`, dans le même ordre, et une seule ligne d'en-têtes

#### Scenario: Colonne déplacée et enregistrée
- **WHEN** dans une copie de l'annuaire en mode design, on descend la première colonne d'un rang, applique, puis enregistre dans la fenêtre de design
- **THEN** seul `app.json` est écrit, et l'annuaire rouvert montre les deux premières colonnes dans l'ordre inverse

#### Scenario: Icône de l'objet choisie
- **WHEN** l'on sélectionne la colonne `nom`, choisit « Icône de l'objet » dans sa fiche, puis applique
- **THEN** la configuration n'a pas d'erreur, et la fenêtre principale montre l'icône de la personne devant chaque nom de la table

#### Scenario: Icônes de colonnes faites sans JSON
- **WHEN** dans une copie de l'annuaire en mode design, on donne à la colonne `situation` une règle de condition `situation` égal à `Marié(e)`, d'icône choisie dans la boîte d'images, à la colonne `contact_autorise` une icône par défaut et sa valeur masquée, puis on applique, enregistre et rouvre l'application
- **THEN** elle s'ouvre sans erreur, la table montre l'icône de la règle pour les seules personnes mariées, et une icône à la place de chaque case à cocher

#### Scenario: Attribut renommé
- **WHEN** l'on renomme `situation` en `etat_civil` dans le modèle, puis applique
- **THEN** le chemin de la colonne et celui de la condition de sa règle deviennent `etat_civil`

#### Scenario: Colonne masquée au départ
- **WHEN** dans une copie de l'annuaire en mode design, on coche « Masquée » pour la colonne `prenom` de `Personne`, puis applique
- **THEN** la table des personnes ne montre plus la colonne `Prénom`

#### Scenario: Colonne d'un conteneur sans JSON
- **WHEN** dans une copie du réseau de stations météo en mode design, on ajoute aux colonnes d'`Intervention` une ligne de conteneur `Station`, choisit `nom` dans la boîte de son chemin, puis applique
- **THEN** la boîte propose les propriétés de `Station`, la configuration n'a pas d'erreur, et la colonne vaut `{ "of": "Station", "path": "nom" }`

#### Scenario: Attribut du conteneur renommé
- **WHEN** l'on renomme ensuite `Station.nom` en `titre` dans le modèle, puis applique
- **THEN** le chemin de cette colonne devient `titre`, et celui d'une colonne `nom` d'une autre classe ne change pas

### Requirement: Chemins de la configuration choisis
Chaque chemin de la configuration, sauf ceux du widget `ContentColumns`, SHALL avoir un bouton de choix, dont la boîte ne rend choisissable que ce que ce champ peut désigner :
- colonne, critère de tri, libellé d'une présentation : un attribut ou une référence non contenante de la classe de la présentation, ou, pour une colonne ou un critère qui déclare `of`, de cette classe ;
- image d'une section `icon` : un attribut, à travers des références simples ;
- fichier d'un sélecteur d'images : un attribut de la classe du sélecteur ;
- champ d'un formulaire, descripteur de propriété : un attribut ou une référence de cette classe ;
- enfant d'un arbre : une référence, à travers des références simples ;
- référence d'une action `Create` : une référence de contenance de la classe qui la porte ;
- données d'une table : une liste de contenance, à travers des contenances simples ou multiples, depuis la classe racine de l'application, ou, pour une table qui déclare `from`, depuis cette classe ;
- liste d'un créateur ou d'un sélecteur d'images : une liste de contenance, à travers des contenances simples, depuis la classe racine de l'application ;
- données d'un arbre : la racine, ou une référence simple de contenance ;
- branche d'une source : la racine, ou une référence de contenance.

Hors des conditions, un chemin SHALL aussi pouvoir se saisir au clavier.

#### Scenario: Colonne ajoutée sans saisie
- **WHEN** dans l'annuaire en mode design, on ajoute une ligne aux colonnes de `Personne`, choisit `notes` dans la boîte de son chemin, puis applique
- **THEN** la colonne a le chemin `notes`, et la table de la fenêtre principale la montre

#### Scenario: Données d'une table
- **WHEN** l'on ouvre la boîte des données de la vue `personnes`
- **THEN** la ligne `personnes`, sous `annuaire`, est sélectionnée et choisissable, et la ligne `annuaire` ne l'est pas

#### Scenario: Image d'une section icône
- **WHEN** l'on ouvre la boîte du champ `Image` de la section icône de `Personne`, et que l'on choisit `notes`
- **THEN** le champ vaut `notes`

#### Scenario: Chemin saisi
- **WHEN** l'on tape `notes` dans le champ `Chemin` d'une colonne, puis applique
- **THEN** la colonne a le chemin `notes`

#### Scenario: Application sans classe racine
- **WHEN** la configuration n'a pas de classe racine
- **THEN** le bouton de choix des données d'une vue est désactivé

#### Scenario: Données à travers une liste
- **WHEN** dans le réseau de stations météo en mode design, on ouvre la boîte des données d'une table, déplie `stations` et choisit `interventions`
- **THEN** le champ vaut `/stations/interventions`
