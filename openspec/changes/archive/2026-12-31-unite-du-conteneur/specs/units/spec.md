## MODIFIED Requirements

### Requirement: Catalogue de grandeurs
Ortelia SHALL fournir les grandeurs `angle` (`deg`, `rad`), `distance` (`mm`, `cm`, `m`, `km`, `NM`), `temperature` (`K`, `degC`, `degF`), `duration` (`ms`, `s`, `min`, `h`, `d`) `area` (`mm2`, `cm2`, `m2`, `ha`, `km2`) et `speed` (`m/s`, `km/h`, `kn`). Une unité SHALL avoir un nom, celui qu'écrit un modèle, un symbole, et sa conversion vers l'unité de référence de sa grandeur : `référence = valeur × factor + offset`. Le nom d'une unité SHALL être unique dans tout le catalogue, et désigner ainsi sa grandeur.

#### Scenario: Degrés Celsius en kelvins
- **WHEN** on convertit 20 de `degC` en `K`
- **THEN** on obtient 293,15

#### Scenario: Mille marin
- **WHEN** on convertit 1 de `NM` en `km`
- **THEN** on obtient 1,852

#### Scenario: Aller et retour
- **WHEN** on convertit une valeur d'une unité du catalogue dans chaque autre unité de sa grandeur, puis en sens inverse
- **THEN** on retrouve la valeur de départ, à un milliardième près

#### Scenario: Nœud
- **WHEN** on convertit 1 de `kn` en `km/h`
- **THEN** on obtient 1,852

### Requirement: Menus des unités
Une entrée `UnitMenus` SHALL montrer un sous-menu par grandeur qu'utilise un attribut du modèle, ou un par grandeur du catalogue si un attribut lit son unité sur un conteneur, dans l'ordre du catalogue, sous le libellé de la grandeur dans la langue courante. Un sous-menu SHALL proposer « Celle du modèle », puis le symbole de chaque unité, celle affichée étant cochée. En choisir une SHALL l'appliquer aussitôt à toute l'application. Sans grandeur utilisée, l'entrée SHALL NOT rien montrer.

#### Scenario: Grandeurs du modèle
- **WHEN** le modèle n'a que des distances et des températures, et que l'application est en français
- **THEN** le menu montre `Distance` et `Température` ; `Température` propose `Celle du modèle`, cochée, `K`, `°C` et `°F`

#### Scenario: Unité cochée
- **WHEN** l'utilisateur choisit `km` dans `Distance`
- **THEN** `km` est cochée, et `Celle du modèle` ne l'est plus

#### Scenario: Menu sans grandeur
- **WHEN** un menu ne contient que l'entrée `UnitMenus`, et que le modèle n'a pas d'unité connue
- **THEN** ce menu est grisé

#### Scenario: Unités portées par les données
- **WHEN** un attribut du modèle lit son unité sur un conteneur
- **THEN** le menu montre toutes les grandeurs du catalogue, celles de l'application comprises

## ADDED Requirements

### Requirement: Unité lue sur un conteneur
La valeur d'un attribut qui déclare `unitFrom` SHALL avoir pour unité le texte de l'attribut `path` du plus proche conteneur de classe `of`, ou d'une de ses sous-classes. Si le catalogue connaît cette unité et si l'attribut est un nombre, la valeur SHALL s'afficher dans l'unité affichée de sa grandeur ; sinon, telle quelle, avec l'unité telle qu'elle est écrite. Sans conteneur de cette classe, ou sans texte, la valeur SHALL s'afficher sans unité.

#### Scenario: Deux capteurs
- **WHEN** un thermomètre a l'unité `degC` et un anémomètre l'unité `m/s`, et que l'utilisateur choisit `km/h` pour les vitesses
- **THEN** le relevé 20 du thermomètre s'affiche `20` en `°C`, et le relevé 10 de l'anémomètre `36` en `km/h`

#### Scenario: Unité inconnue d'un capteur
- **WHEN** l'unité d'un capteur est `hPa`, absente du catalogue
- **THEN** ses relevés s'affichent sans conversion, en `hPa`

#### Scenario: Unité d'un capteur changée
- **WHEN** l'unité d'un capteur passe de `degC` à `K`
- **THEN** les nombres enregistrés de ses relevés ne changent pas, et ils s'affichent en `K`

### Requirement: Unité dans la cellule
Une colonne de table dont un attribut lit son unité sur un conteneur SHALL écrire l'unité après chaque nombre, séparée par une espace, et SHALL NOT en montrer dans l'en-tête. Le filtre de texte SHALL lire ce texte entier.

#### Scenario: Table des mesures
- **WHEN** une table montre le relevé 10,1 d'un capteur en `degC` et le relevé 9,9 d'un capteur en `m/s`
- **THEN** les cellules montrent `10,1 °C` et `9,9 m/s`, et l'en-tête `Valeur`

#### Scenario: Filtre par l'unité
- **WHEN** on saisit `°C` dans le filtre de cette table
- **THEN** seuls les relevés de température restent

### Requirement: Tri selon la grandeur
Le tri d'une telle colonne SHALL grouper les lignes par grandeur, dans l'ordre du catalogue, puis par unité inconnue du catalogue, dans l'ordre de leurs noms, puis les valeurs sans unité ; dans un groupe, il SHALL comparer les valeurs ramenées à une même unité. Le tri décroissant SHALL inverser le tout, les lignes sans valeur restant les dernières.

#### Scenario: Températures dans deux unités
- **WHEN** on trie, en ordre croissant, les relevés 20 `degC`, 280 `K` et 3 `m/s`
- **THEN** l'ordre est 280 `K`, 20 `degC`, 3 `m/s`

### Requirement: Bornes selon la grandeur
Le filtre d'une telle colonne SHALL proposer des bornes si les valeurs que gardent les autres filtres ont toutes la même grandeur, ou la même unité inconnue du catalogue, ou aucune unité. Les bornes SHALL se lire et se montrer dans l'unité affichée, dont le filtre montre le symbole. Sinon, le filtre SHALL inviter à filtrer d'abord les lignes. Une borne posée SHALL écarter les valeurs d'une autre grandeur, et rester proposée quand les autres filtres changent.

#### Scenario: Grandeurs mêlées
- **WHEN** la table montre des températures et des vitesses, et que l'on ouvre le filtre de la colonne
- **THEN** le filtre ne propose pas de borne, et invite à filtrer d'abord

#### Scenario: Températures seules
- **WHEN** un autre filtre ne garde que des températures en `degC`, que l'on saisit la borne basse `10`, puis que l'on retire l'autre filtre
- **THEN** la table ne garde que les températures d'au moins 10 °C

#### Scenario: Borne et changement d'unité affichée
- **WHEN** cette borne est posée, et que l'utilisateur choisit `K` pour les températures
- **THEN** les lignes gardées sont les mêmes, et la borne se montre `283,15`

### Requirement: Unité dans un formulaire
Le libellé du champ d'un tel attribut SHALL se terminer par l'unité de l'objet montré, lue dans la copie de travail ; sans objet, il SHALL NOT en avoir. Le champ SHALL se lire et se montrer dans l'unité affichée. Une table de contenu SHALL montrer l'unité de ses lignes dans l'en-tête.

#### Scenario: Libellé selon le relevé
- **WHEN** un formulaire montre un relevé d'un capteur en `degC`, puis un relevé d'un capteur en `m/s`
- **THEN** le libellé est `Valeur (°C)`, puis `Valeur (m/s)`

#### Scenario: Unité choisie sans appliquer
- **WHEN** le formulaire d'un capteur montre la table de ses relevés, et que l'on change son unité de `degC` en `K` sans appliquer
- **THEN** l'en-tête de la table passe de `Valeur (°C)` à `Valeur (K)`

#### Scenario: Saisie dans l'unité affichée
- **WHEN** les vitesses s'affichent en `km/h`, et que l'on saisit `36` pour un relevé d'un capteur en `m/s`, puis que l'on applique
- **THEN** la valeur enregistrée est 10

### Requirement: Export CSV du nombre seul
L'export CSV d'une telle colonne SHALL écrire le nombre dans l'unité affichée, sans son unité.

#### Scenario: Relevé exporté
- **WHEN** on exporte en CSV une table qui montre `10,1 °C`, avec la virgule comme séparateur décimal
- **THEN** le champ du fichier est `10,1`
