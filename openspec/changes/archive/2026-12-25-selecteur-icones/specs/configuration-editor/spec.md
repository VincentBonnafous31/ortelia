# Spec Delta

## ADDED Requirements

### Requirement: Icônes choisies par leur image
Dans la fenêtre de design, chaque champ de la configuration qui désigne une icône (icône par défaut, icône d'une règle, icône d'une décoration), et le fichier d'une icône, SHALL avoir un bouton de choix qui ouvre la boîte d'images du dossier `icons` de l'application (voir `image-chooser`). Une icône SHALL être montrée par sa propre image dans l'arbre, les listes et le bandeau.

#### Scenario: Icônes de l'annuaire refaites sans JSON
- **WHEN** dans une copie de l'annuaire sans icône ni section icône, on crée la section icône de `Personne`, importe un SVG dans la boîte de son icône par défaut, le choisit, applique et enregistre, puis que l'on rouvre l'application
- **THEN** elle s'ouvre sans erreur, et l'arbre dessine cette image devant chaque personne

#### Scenario: Icône d'une règle
- **WHEN** l'on ajoute une règle à une section icône
- **THEN** le champ `Icône` de sa ligne a une liste et un bouton de choix, qui ouvre la boîte d'images

#### Scenario: Bandeau d'une icône
- **WHEN** l'on sélectionne l'icône `personne` dans l'arbre
- **THEN** le bandeau du formulaire montre l'image de `icons/personne.svg`

## MODIFIED Requirements

### Requirement: Fichiers d'icônes vérifiés
La vérification de la configuration éditée SHALL lire le fichier de chaque icône déclarée, relatif au dossier de l'application, comme à l'ouverture. Un fichier absent, illisible ou qui n'est pas un SVG valide SHALL être un problème de sévérité erreur sur la propriété du fichier de cette icône, avec le message de l'ouverture, et compter parmi les erreurs qui empêchent l'application de s'ouvrir. Un fichier ajouté, corrigé ou remplacé SHALL être pris en compte à la modification suivante, ou dès qu'une fenêtre d'Ortelia reprend le focus.

#### Scenario: Fichier d'icône absent
- **WHEN** dans une copie de l'annuaire en mode design, on crée une icône `essai` de fichier `icons/essai.svg`, qui n'existe pas, et l'on applique
- **THEN** le champ du fichier de cette icône a une erreur, et Enregistrer ouvre la boîte « Configuration en erreur »

#### Scenario: Fichier qui n'est pas un SVG
- **WHEN** le fichier d'une icône devient `personnes.json` et est appliqué
- **THEN** le champ du fichier de cette icône a une erreur

#### Scenario: Fichier ajouté ensuite
- **WHEN** `icons/essai.svg`, un SVG valide, est créé dans la copie, puis qu'une autre modification est appliquée
- **THEN** l'icône n'a plus d'erreur

#### Scenario: Fichier ajouté, retour dans la fenêtre
- **WHEN** `icons/essai.svg`, un SVG valide, est créé dans la copie, puis que la fenêtre de design reprend le focus
- **THEN** l'icône n'a plus d'erreur

### Requirement: Chemins de la configuration choisis
Chaque chemin de la configuration, sauf ceux du widget `ContentColumns`, SHALL avoir un bouton de choix, dont la boîte ne rend choisissable que ce que ce champ peut désigner :
- colonne, critère de tri, libellé d'une présentation : un attribut ou une référence non contenante de la classe de la présentation ;
- image d'une section `icon` : un attribut, à travers des références simples ;
- fichier d'un sélecteur d'images : un attribut de la classe du sélecteur ;
- champ d'un formulaire, descripteur de propriété : un attribut ou une référence de cette classe ;
- enfant d'un arbre : une référence, à travers des références simples ;
- référence d'une action `Create` : une référence de contenance de la classe qui la porte ;
- données d'une table, liste d'un créateur ou d'un sélecteur d'images : une liste de contenance depuis la classe racine de l'application ;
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
