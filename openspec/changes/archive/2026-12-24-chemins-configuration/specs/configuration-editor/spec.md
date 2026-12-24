## MODIFIED Requirements

### Requirement: Renommage suivi par la configuration
Renommer une classe, une propriété ou un littéral du modèle édité SHALL changer ce que la configuration écrit pour le désigner, chemins compris (voir `object-chooser`), et rendre la source `application` modifiée si ce nom y est écrit. Un nom cité entre accolades dans le gabarit d'un libellé SHALL NOT changer.

#### Scenario: Classe renommée
- **WHEN** dans une copie de l'annuaire en mode design, on renomme la classe `Personne` en `Individu`, applique, puis enregistre dans la fenêtre de design
- **THEN** l'annuaire rouvert depuis cette copie s'ouvre sans erreur, et sa table montre les dix personnes

#### Scenario: Attribut cité par une colonne
- **WHEN** l'on renomme l'attribut `prenom` en `prenoms` et applique
- **THEN** la colonne, le critère de tri et le champ de formulaire de chemin `prenom` ont le chemin `prenoms`, et aucune erreur n'est signalée

#### Scenario: Référence citée par des données
- **WHEN** l'on renomme la référence `personnes` de `Annuaire` en `membres` et applique
- **THEN** la source `personnes` a pour cible `/annuaire/membres`, et la vue `personnes` les mêmes données

#### Scenario: Modèle et configuration enregistrés
- **WHEN** après avoir renommé `prenom` en `prenoms` dans une copie, on enregistre dans la fenêtre de design puis dans la fenêtre principale, et l'on rouvre l'application
- **THEN** elle s'ouvre sans erreur, et sa table montre les prénoms

## ADDED Requirements

### Requirement: Chemins de la configuration choisis
Chaque chemin de la configuration SHALL avoir un bouton de choix, dont la boîte ne rend choisissable que ce que ce champ peut désigner :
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

### Requirement: Conditions de la configuration éditées
Une condition de la configuration (`visible` d'un élément, règle ou décoration d'une icône, enfant d'arbre, classe choisissable) SHALL s'éditer comme celle d'une contrainte : chemin choisi dans la boîte et non saisi, valeur et opérateurs selon l'attribut désigné (voir `typed-comparisons`).

#### Scenario: Condition `visible` construite sans saisir de chemin
- **WHEN** dans l'annuaire en mode design, on donne au champ `notes` du formulaire de `Personne` la condition `Comparaison`, choisit `contact_autorise` pour chemin et `vrai` pour valeur, puis applique
- **THEN** la configuration n'a pas d'erreur, et la fenêtre principale ne montre le champ `notes` que pour une personne dont le contact est autorisé
