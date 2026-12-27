## ADDED Requirements

### Requirement: Actions proposées
La configuration d'une table ou d'un arbre SHALL proposer des actions d'après ses données : pour une table, une création par classe concrète que sa liste accepte, puis une suppression ; pour un arbre, une création par classe concrète de chaque liste qu'il montre, puis une suppression. Un arbre sans liste SHALL NOT avoir d'action proposée, ni une liste qu'une source en lecture seule remplit. Une table des problèmes, un formulaire et une vue vide n'ont pas d'actions. Deux créations de la même classe SHALL être distinguées par la classe du contenant et la liste.

#### Scenario: Actions de l'annuaire
- **WHEN** les vues `personnes` et `arbre` montrent leur configuration
- **THEN** chacune propose `Ajouter : Personne` puis `Supprimer`, cochées dans le menu, et cochées aussi dans le bandeau pour la table ; l'arbre n'a pas de case de bandeau

#### Scenario: Plusieurs classes et plusieurs listes
- **WHEN** la classe `Annuaire` a une seconde liste, `services`, dont le type a une sous-classe concrète
- **THEN** la table de `services` propose une création par classe, et l'arbre une par classe des deux listes

#### Scenario: Même classe dans deux listes
- **WHEN** l'arbre montre deux listes d'`Annuaire` de type `Personne`, `personnes` et `anciens`
- **THEN** ses créations sont `Ajouter : Personne (Annuaire, personnes)` et `Ajouter : Personne (Annuaire, anciens)`

#### Scenario: Données en lecture seule
- **WHEN** la source `personnes` est en lecture seule, et qu'on ajoute une table de ses données
- **THEN** sa configuration ne propose aucune action, et celle de l'arbre de l'annuaire, sans autre liste, non plus

### Requirement: Cases d'une action
Une case SHALL être cochée quand la vue cite l'action à cet endroit, sous-menus compris. Pour une vue vide ou un autre genre que le sien, toutes SHALL être décochées. Une action que la vue cite sans qu'elle soit proposée SHALL avoir sa ligne, à son libellé, après les autres. Changer le genre ou les données SHALL oublier les cases changées ; une case changée dont la ligne disparaît SHALL être oubliée aussi.

#### Scenario: Vue ajoutée
- **WHEN** on ajoute une vue dans l'annuaire
- **THEN** `Ajouter : Personne` et `Supprimer` sont proposées, décochées

#### Scenario: Autre action citée
- **WHEN** le menu de `personnes` cite aussi une action `SaveAll` sans libellé
- **THEN** une troisième ligne, `Enregistrer`, est cochée dans le menu seul

#### Scenario: Case remise
- **WHEN** on décoche puis recoche une case
- **THEN** le bandeau ne signale aucun réglage en cours, et Appliquer est grisé

#### Scenario: Données changées
- **WHEN** on coche une case, puis qu'on choisit d'autres données
- **THEN** la case changée est oubliée ; choisir de nouveau les mêmes la garde

### Requirement: Action réutilisée
Cocher une case SHALL utiliser l'action de l'application qui fait déjà ce que la ligne propose, celle que la vue cite d'abord. Une création convient si elle crée la même classe dans la même liste, pour ce contenant ; une suppression, si elle accepte tous les objets que la ligne supprime. Une ligne SHALL dire, en infobulle, l'action qui existe, ou qu'elle sera créée.

#### Scenario: Seconde table
- **WHEN** on ajoute une table de `/annuaire/personnes` dans l'annuaire, qu'on coche ses quatre cases et qu'on applique
- **THEN** son bandeau et son menu citent `ajouter-personne` et `supprimer-personne`, et la configuration n'a pas d'action de plus

#### Scenario: Case décochée
- **WHEN** on décoche `Supprimer` du bandeau de `personnes`, et qu'on applique
- **THEN** le bandeau n'a plus que `ajouter-personne`, le menu n'a pas changé, et l'action existe toujours

#### Scenario: Sous-menu vidé
- **WHEN** on décoche du menu la seule action d'un sous-menu, et qu'on applique
- **THEN** le sous-menu est retiré

### Requirement: Action créée
Quand aucune action ne convient, Appliquer SHALL la créer, une fois pour les deux cases, avec un identifiant libre fait du verbe et de la classe, dans la langue des textes d'Ortelia, et un texte neuf, de clé `action-` suivie de l'identifiant, rempli dans chaque langue de l'application. Une suppression SHALL être limitée à la classe de la liste d'une table, ou à celle des listes d'un arbre s'il n'y en a qu'une ; sinon elle accepte tout objet. Un texte de cette clé que rien ne cite SHALL être repris tel quel. Une case cochée puis décochée avant Appliquer ne crée rien.

#### Scenario: Actions de l'annuaire refaites
- **WHEN** l'annuaire n'a pas d'action, qu'on coche les quatre cases de `personnes`, puis qu'on applique
- **THEN** en une transaction, la configuration a les actions `ajouter-personne` (contenant `Annuaire`, référence `personnes`, Ctrl+N) et `supprimer-personne` (classe `Personne`, Suppr), de textes `Ajouter : Personne` et `Supprimer` en français, `Add: Person` et `Delete` en anglais, et elle est sans erreur

#### Scenario: Personne ajoutée et supprimée
- **WHEN** on clique ensuite sur `Ajouter : Personne`, puis qu'on supprime la personne créée
- **THEN** la table a onze lignes, puis dix

#### Scenario: Sous-classe
- **WHEN** la liste accepte `Service` et sa sous-classe `Agence`, et qu'on coche la création de chacune
- **THEN** l'action de `Agence` déclare sa classe, et celle de `Service` n'en déclare pas

### Requirement: Raccourci d'une action créée
Une création SHALL recevoir le premier de Ctrl+N et Ctrl+Maj+N qu'aucune action de l'application n'utilise ; une suppression SHALL recevoir Suppr, si aucune action de la vue ni de la fenêtre ne l'utilise ; sinon aucun raccourci. Si les cases cochées donnaient le même raccourci à deux actions de la vue, Appliquer SHALL être grisé, avec sa raison.

#### Scenario: Raccourcis pris
- **WHEN** une table propose trois créations, et qu'on les coche toutes dans une application sans action
- **THEN** la première a Ctrl+N, la deuxième Ctrl+Maj+N, la troisième aucun raccourci

#### Scenario: Suppression dans une autre table
- **WHEN** `supprimer-personne` a déjà le raccourci Suppr, et qu'on coche `Supprimer` pour la table des services
- **THEN** l'action créée, `supprimer-service`, a aussi Suppr, et la configuration est sans erreur

#### Scenario: Même raccourci dans une vue
- **WHEN** deux créations de l'application ont Ctrl+N, et qu'on les coche dans le même arbre
- **THEN** Appliquer est grisé, et la raison cite Ctrl+N

### Requirement: Affichage des actions d'une vue
L'interface SHALL dessiner les actions en une grille, une ligne par action et une colonne par endroit, chaque case nommée par son action et son endroit, et émettre une intention par case cliquée.

#### Scenario: Case cliquée
- **WHEN** dans un test sans écran, on clique sur la case `Menu` de `Supprimer`
- **THEN** l'interface émet la seule intention de changer cette case pour cette vue

#### Scenario: Actions en anglais
- **WHEN** l'annuaire est en anglais, et que `personnes` montre sa configuration
- **THEN** les lignes sont `Add: Person` et `Delete`, et les colonnes `Toolbar` et `Menu`
