## ADDED Requirements

### Requirement: Suivi d'une table dans sa configuration
Pour une table, sauf celle des problèmes, la configuration SHALL proposer dans le groupe `Bandeau` la case `Suivre la sélection`, avec les règles de celle d'un arbre.

#### Scenario: Suivi coché
- **WHEN** on partage la sélection de la table de l'annuaire avec celle de l'arbre, qu'on coche `Suivre la sélection`, et qu'on applique
- **THEN** son widget a `followSelection` à `true`, et la table a le bouton, actif

### Requirement: Données de l'objet sélectionné
Pour une table, la configuration SHALL proposer aussi, après les chemins depuis la racine, chaque liste contenante du modèle qu'aucun de ces chemins n'atteint, depuis la classe qui la déclare ; son libellé dit que la liste est celle de l'objet sélectionné. Elle SHALL NOT être choisie au départ s'il existe un chemin depuis la racine. La choisir puis appliquer SHALL écrire `from` et `data` ; la table SHALL montrer aussitôt la liste de l'objet déjà sélectionné, sans attendre une autre sélection. Choisir ensuite un chemin depuis la racine SHALL retirer `from`. Ces données ne demandent pas de fichier. Tant que la sélection choisie ne fait rien recevoir à la table, Appliquer SHALL être grisé, avec sa raison.

#### Scenario: Mesures proposées
- **WHEN** on ajoute une vue table au réseau de stations météo
- **THEN** ses données proposent `/stations (Station)`, `/zones (ZoneAlerte)`, puis notamment `Capteur de la sélection : /mesures (Mesure)`

#### Scenario: Mesures choisies
- **WHEN** on choisit ces données, en partageant la sélection de l'arbre, et qu'on applique
- **THEN** le widget a `"from": "Capteur"` et `"data": "/mesures"`, la configuration est sans erreur, et la vue montre les mesures du capteur sélectionné dans l'arbre

#### Scenario: Sélection à part
- **WHEN** on choisit ces données et qu'on met la sélection de la vue à part
- **THEN** Appliquer est grisé, et la raison demande de partager la sélection

#### Scenario: Retour à un chemin depuis la racine
- **WHEN** la vue `mesures` montre sa configuration, qu'on choisit `/stations` et qu'on applique
- **THEN** le widget a `"data": "/stations"`, et n'a plus la clé `from`

## MODIFIED Requirements

### Requirement: Boutons d'un arbre
Pour un arbre, la configuration SHALL proposer une case par bouton de son bandeau : `Tout déplier`, `Tout replier` et `Suivre la sélection`, cochées d'après son widget. Appliquer SHALL écrire les cases changées, et elles seules : cocher met la clé à `true`, décocher la retire. `Suivre la sélection` SHALL être grisée et décochée, avec sa raison, quand la sélection choisie ne fait rien recevoir à l'arbre ; si elle le fait de nouveau, la case SHALL retrouver son état.

#### Scenario: Boutons cochés
- **WHEN** on coche les trois cases dans la configuration de l'arbre de l'annuaire, et qu'on applique
- **THEN** son widget a `expandAll`, `collapseAll` et `followSelection` à `true`, et l'arbre a les trois boutons

#### Scenario: Bouton décoché
- **WHEN** l'arbre déclare `"followSelection": false`, qu'on décoche `Suivre la sélection` et qu'on applique
- **THEN** le widget n'a plus la clé `followSelection`

#### Scenario: Case remise
- **WHEN** on coche `Tout déplier`, puis qu'on le décoche
- **THEN** la configuration n'a plus de réglage en cours, et Appliquer est grisé

#### Scenario: Sélection à part
- **WHEN** l'arbre suit la sélection, qu'on met sa sélection à part, puis qu'on la partage de nouveau
- **THEN** la case du suivi est grisée et décochée avec sa raison, puis active et cochée

#### Scenario: Autre genre
- **WHEN** la configuration d'un formulaire ou d'une vue vide est montrée
- **THEN** elle ne propose aucune de ces cases

#### Scenario: Case dessinée
- **WHEN** dans un test sans écran, on clique sur la case `Tout déplier` de la configuration de l'arbre
- **THEN** l'interface émet la demande de cocher ce bouton
