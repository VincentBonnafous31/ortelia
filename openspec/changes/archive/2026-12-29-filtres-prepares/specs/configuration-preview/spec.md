## MODIFIED Requirements

### Requirement: Réglages de l'utilisateur et valeurs déclarées
Quand la configuration change, une valeur déclarée qui change SHALL l'emporter sur le réglage de l'utilisateur, et tout autre réglage SHALL être gardé. Sont comparés un à un, par l'identifiant de leur vue ou de leur split : la liste ordonnée des colonnes, la largeur de chaque colonne, son masquage, le tri, les parts d'un split, l'activité du suivi de la sélection, le filtre préparé choisi et la taille de la fenêtre. Le filtre de texte, celui de chaque colonne et la langue choisie SHALL être gardés. L'état de session enregistré ensuite SHALL porter les valeurs montrées.

#### Scenario: Largeur déclarée changée
- **WHEN** l'utilisateur a élargi `nom` à 200 points et `prenom` à 180, puis que la largeur déclarée de `nom` passe de 140 à 150
- **THEN** `nom` a 150 points de large, et `prenom` 180

#### Scenario: Libellé changé
- **WHEN** l'utilisateur a trié la table par date de naissance et mis `prenom` en tête, puis qu'un libellé est changé
- **THEN** le tri et l'ordre des colonnes sont gardés

#### Scenario: Taille de la fenêtre
- **WHEN** la largeur déclarée de la fenêtre passe de 1000 à 1200
- **THEN** la fenêtre principale reçoit la demande de prendre 1200 points de large, et sa hauteur est gardée

#### Scenario: Réouverture avec l'état de session
- **WHEN** dans une copie de l'annuaire ouverte avec état de session et déjà fermée une fois, on descend la première colonne et change la largeur de `nom` en mode design, applique, enregistre, ferme l'application, puis la rouvre avec état de session
- **THEN** la table a le nouvel ordre et la nouvelle largeur

#### Scenario: Colonnes choisies gardées
- **WHEN** l'utilisateur a montré `notes` et masqué `prenom`, puis que la largeur déclarée de `nom` est changée
- **THEN** `notes` est toujours montrée et `prenom` masquée

#### Scenario: Colonne masquée en mode design
- **WHEN** l'utilisateur a montré `notes`, puis que `taille` est déclarée masquée
- **THEN** `taille` est masquée, et `notes` toujours montrée

#### Scenario: Colonne filtrée gardée
- **WHEN** la table ne garde que `MARIE` pour `situation`, puis que la largeur de `nom` est changée en mode design et appliquée
- **THEN** la table montre les mêmes lignes, et `situation` est toujours filtrée

#### Scenario: Filtre préparé gardé
- **WHEN** l'utilisateur a choisi le filtre préparé `maries`, puis que son libellé et la largeur de `nom` sont changés en mode design et appliqués
- **THEN** `maries` est toujours choisi, sous son nouveau libellé

#### Scenario: Filtre rendu actif
- **WHEN** l'utilisateur a choisi le filtre préparé `maries`, puis que `joignables` est déclaré actif à l'ouverture en mode design et appliqué
- **THEN** `joignables` est choisi
