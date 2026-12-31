## ADDED Requirements

### Requirement: Listes rassemblées
Une table dont le chemin de données traverse des listes SHALL montrer les objets de toutes les listes qu'il atteint : ceux du premier objet de la première liste, puis ceux du suivant, et ainsi de suite, chacun dans l'ordre de sa liste. Le tri, les filtres, le compteur, la sélection, l'envoi et la réception SHALL porter sur l'ensemble, comme sur une seule liste.

#### Scenario: Interventions de toutes les stations
- **WHEN** une table a pour données `/stations/interventions`, que la première station a deux interventions, la deuxième aucune et la troisième une
- **THEN** elle a trois lignes : les deux de la première station, puis celle de la troisième, et son compteur indique `3`

#### Scenario: Station supprimée
- **WHEN** l'on supprime la première station, une de ses interventions étant sélectionnée dans la table
- **THEN** la table n'a plus que l'intervention de la troisième, et sa sélection est vide

#### Scenario: Station déplacée
- **WHEN** la troisième station passe avant la première
- **THEN** son intervention est la première ligne

#### Scenario: Intervention reçue
- **WHEN** la table reçoit la sélection de l'intervention de la troisième station
- **THEN** cette ligne est sélectionnée ; la sélection d'une station, elle, ne change pas les lignes

### Requirement: Colonne lue sur un conteneur
Une colonne qui déclare `of` SHALL montrer, pour chaque ligne, le plus proche conteneur de cette classe, ou d'une de ses sous-classes, à une hauteur quelconque : la valeur de sa propriété `path`, ou, sans `path`, le libellé de cet objet dans le jeu de présentations de la vue. Elle SHALL avoir l'alignement, le format et la comparaison que la même propriété a dans la table de cette classe ; un libellé est comparé et filtré comme un texte ; changer de langue SHALL retirer le filtre d'une colonne de libellés, dont les textes changent. Une ligne sans tel conteneur SHALL avoir une cellule vide. L'icône et le style de la colonne sont ceux de l'objet de la ligne, comme dans toute colonne. Deux classes d'une même liste SHALL partager la colonne de même `of` et de même `path` ; elle MUST NOT être partagée avec une colonne des objets de la liste, même de même nom.

#### Scenario: Nom de la station
- **WHEN** la table des interventions de toutes les stations a les colonnes `{ "of": "Station", "path": "nom" }` et `date`
- **THEN** chaque ligne montre le nom de la station qui contient l'intervention

#### Scenario: Libellé de la station
- **WHEN** elle a la colonne `{ "of": "Station" }`, et que le libellé de `Station` est le gabarit `{code} {nom}`
- **THEN** chaque ligne montre le code et le nom de la station

#### Scenario: Tri et filtre
- **WHEN** l'on trie par la colonne de la station, puis ne garde que `Aigoual` dans l'entonnoir de cette colonne
- **THEN** les interventions sont groupées par station, dans l'ordre des textes, puis seules celles de l'Aigoual restent ; le filtre de texte global trouve aussi le nom d'une station

#### Scenario: Filtre d'un libellé et langue
- **WHEN** l'on ne garde qu'une station dans l'entonnoir de la colonne des libellés, puis change de langue
- **THEN** cette colonne n'a plus de filtre, et toutes les interventions sont montrées ; le filtre d'une autre colonne reste

#### Scenario: Station renommée
- **WHEN** l'on change le nom d'une station dans son formulaire, puis applique
- **THEN** les lignes de ses interventions montrent le nouveau nom

#### Scenario: Même nom de propriété
- **WHEN** la table a les colonnes `{ "of": "Station", "path": "code" }` et `code`, un attribut de la classe des lignes
- **THEN** elle a deux colonnes, triées et filtrées chacune pour elle

## MODIFIED Requirements

### Requirement: Lignes de la table
Une vue table SHALL afficher une ligne par objet de la liste désignée par son chemin de données, depuis la racine ou depuis l'objet reçu (voir « Liste de l'objet reçu »), ou de celles que ce chemin rassemble (voir « Listes rassemblées »), dans l'ordre de la liste tant qu'aucun tri ni filtre ne s'applique.

#### Scenario: Personnes de l'annuaire
- **WHEN** la table de `test-data/annuaire` est calculée, sans tri ni filtre
- **THEN** elle a dix lignes, dans l'ordre de `personnes.json`, la première étant Marie Dupont

### Requirement: Texte des en-têtes
L'en-tête d'une colonne SHALL être le libellé de son attribut, cherché pour la classe affichée si elle a cet attribut, sinon pour la première classe qui l'a. Si l'attribut déclare une unité, elle SHALL suivre le libellé entre parenthèses ; dans une colonne partagée, seulement si toutes les classes ont la même. L'en-tête d'une colonne lue sur un conteneur SHALL commencer par le libellé de la classe que déclare `of`, suivi de deux-points et de celui de la propriété ; sans `path`, c'est le libellé de la classe seul.

#### Scenario: En-tête avec unité
- **WHEN** la colonne `taille`, d'unité `m`, a pour libellé `Taille`
- **THEN** son en-tête est `Taille (m)`

#### Scenario: Unités différentes
- **WHEN** deux sous-classes ont chacune un attribut `valeur`, l'un en `mm`, l'autre en `degC`, qui partagent une colonne
- **THEN** son en-tête n'a pas d'unité

#### Scenario: En-tête d'une colonne de conteneur
- **WHEN** la table des interventions a les colonnes `{ "of": "Station" }` et `{ "of": "Station", "path": "altitude" }`, d'unité `m`
- **THEN** leurs en-têtes sont `Station` et `Station : Altitude (m)` ; en anglais, le deux-points n'a pas d'espace devant lui

### Requirement: Liste de l'objet reçu
Une table qui déclare `from` SHALL montrer la liste, ou les listes rassemblées, que son chemin atteint depuis un objet de départ, donné par chaque événement `Select` qu'elle reçoit. Un objet reçu de la classe `from`, ou d'une sous-classe, est son propre objet de départ ; un objet reçu qui est dans une liste atteinte par ce chemin a pour objet de départ celui de cette liste. Quand les objets reçus ont tous le même objet de départ, la table SHALL montrer sa liste, et sélectionner ceux des objets reçus qui y sont. Sinon, quand aucun objet n'est reçu, avant le premier événement, et quand l'objet de départ n'est plus dans le document, elle SHALL être vide. Les colonnes, le tri, le filtre et les largeurs restent quand la liste change. Changer de liste MUST NOT envoyer d'événement.

#### Scenario: Capteur sélectionné
- **WHEN** l'arbre envoie sur un canal que reçoit la table `mesures`, qui part de `Capteur`, et qu'on y sélectionne le capteur `T1`, puis `T2`
- **THEN** la table montre les mesures de `T1`, puis celles de `T2`, sans sélection

#### Scenario: Autre objet sélectionné
- **WHEN** on sélectionne ensuite une station dans l'arbre
- **THEN** la table est vide

#### Scenario: Mesure reçue
- **WHEN** la table reçoit une mesure de `T1`, envoyée par une autre vue
- **THEN** elle montre les mesures de `T1`, et cette mesure est sélectionnée

#### Scenario: Capteurs différents
- **WHEN** l'événement porte `T1` et `T2`, ou une mesure de chacun
- **THEN** la table est vide

#### Scenario: Mesure sélectionnée dans la table
- **WHEN** la table montre les mesures de `T1`, envoie et reçoit le même canal, et qu'on y clique sur une mesure
- **THEN** elle montre toujours les mesures de `T1`, et le formulaire montre la mesure

#### Scenario: Tri gardé
- **WHEN** la table est triée par instant décroissant et filtrée par `2026`, et qu'on sélectionne un autre capteur
- **THEN** les mesures de ce capteur sont triées et filtrées de même

#### Scenario: Capteur supprimé
- **WHEN** la table montre les mesures de `T1`, et qu'on supprime `T1`
- **THEN** la table est vide, puis montre la liste de l'objet que l'arbre sélectionne, s'il est un capteur

#### Scenario: Listes rassemblées de l'objet reçu
- **WHEN** une table déclare `from` `Reseau` et les données `/stations/interventions`, et reçoit une intervention
- **THEN** elle montre les interventions de toutes les stations de son réseau, et cette intervention est sélectionnée
