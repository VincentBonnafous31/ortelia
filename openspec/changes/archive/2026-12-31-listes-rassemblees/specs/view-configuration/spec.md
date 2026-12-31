## MODIFIED Requirements

### Requirement: Données proposées
Pour une table, la configuration SHALL proposer les chemins de données qui finissent par une liste ; pour un arbre, la racine `/`, puis les chemins de références simples. Ce sont ceux que la vérification accepte (voir `app-config`), dans l'ordre du modèle, chacun suivi du nom de sa classe ; un chemin ne passe pas deux fois par la même référence. Pour une table, chaque liste qu'aucun de ces chemins n'atteint, mais qu'on atteint à travers d'autres listes, SHALL suivre, une fois, par son chemin le plus court ; elle SHALL NOT être choisie au départ s'il existe un autre chemin depuis la racine.

#### Scenario: Données de l'annuaire
- **WHEN** une vue de l'annuaire montre sa configuration
- **THEN** le genre table propose `/annuaire/personnes (Personne)` seul, et le genre arbre `/ (Racine)` et `/annuaire (Annuaire)`

#### Scenario: Classe qui se contient
- **WHEN** la classe racine `Dossier` a une liste contenante `enfants` et une référence simple contenante `parent`, toutes deux de type `Dossier`
- **THEN** une table propose `/enfants` et `/parent/enfants`, et rien d'autre

#### Scenario: Interventions de toutes les stations
- **WHEN** on ajoute une vue table au réseau de stations météo
- **THEN** ses données proposent `/stations (Station)` et `/zones (ZoneAlerte)`, puis `/stations/equipements (Equipement)` et `/stations/interventions (Intervention)` ; choisir cette dernière puis appliquer montre les interventions de toutes les stations

### Requirement: Données de l'objet sélectionné
Pour une table, la configuration SHALL proposer aussi, après les chemins depuis la racine, chaque liste contenante du modèle qu'aucun de ces chemins n'atteint sans traverser de liste, depuis la classe qui la déclare ; son libellé dit que la liste est celle de l'objet sélectionné. Elle SHALL NOT être choisie au départ s'il existe un chemin depuis la racine. La choisir puis appliquer SHALL écrire `from` et `data` ; la table SHALL montrer aussitôt la liste de l'objet déjà sélectionné, sans attendre une autre sélection. Choisir ensuite un chemin depuis la racine SHALL retirer `from`. Ces données ne demandent pas de fichier. Tant que la sélection choisie ne fait rien recevoir à la table, Appliquer SHALL être grisé, avec sa raison.

#### Scenario: Mesures proposées
- **WHEN** on ajoute une vue table au réseau de stations météo
- **THEN** ses données proposent `/stations (Station)`, `/zones (ZoneAlerte)`, puis notamment `Station de la sélection : /interventions (Intervention)` et `Capteur de la sélection : /mesures (Mesure)`

#### Scenario: Mesures choisies
- **WHEN** on choisit ces données, en partageant la sélection de l'arbre, et qu'on applique
- **THEN** le widget a `"from": "Capteur"` et `"data": "/mesures"`, la configuration est sans erreur, et la vue montre les mesures du capteur sélectionné dans l'arbre

#### Scenario: Sélection à part
- **WHEN** on choisit ces données et qu'on met la sélection de la vue à part
- **THEN** Appliquer est grisé, et la raison demande de partager la sélection

#### Scenario: Retour à un chemin depuis la racine
- **WHEN** la vue `mesures` montre sa configuration, qu'on choisit `/stations` et qu'on applique
- **THEN** le widget a `"data": "/stations"`, et n'a plus la clé `from`
