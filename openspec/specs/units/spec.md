# units Specification

## Purpose

Donner un sens aux unités d'un modèle : les reconnaître dans un catalogue de grandeurs, laisser l'utilisateur choisir l'unité dans laquelle une grandeur s'affiche, et convertir à l'affichage et à la saisie sans changer les données.

## Requirements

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

### Requirement: Unité d'un attribut reconnue
Les valeurs d'un attribut de type entier ou décimal dont l'unité est dans le catalogue SHALL pouvoir s'afficher dans chaque unité de la même grandeur. L'unité d'un attribut d'un autre type, ou une unité absente du catalogue, SHALL s'afficher telle que le modèle l'écrit, sans conversion.

#### Scenario: Unité inconnue
- **WHEN** un attribut a pour unité `hPa`, que ni Ortelia ni l'application ne déclare
- **THEN** son libellé se termine par `(hPa)`, et sa valeur n'est jamais convertie

### Requirement: Unité affichée d'une grandeur
Une grandeur SHALL s'afficher dans l'unité que l'utilisateur a choisie, sinon dans celle que déclare `app.json`, sinon dans l'unité du modèle, propre à chaque attribut. Le choix de l'utilisateur SHALL pouvoir être l'unité du modèle. Quand l'unité déclarée d'une grandeur change en mode design, elle SHALL remplacer ce choix.

#### Scenario: Unité du modèle par défaut
- **WHEN** une application a une altitude en `m` et une portée en `km`, sans déclaration ni choix
- **THEN** l'altitude s'affiche en mètres et la portée en kilomètres

#### Scenario: Unité choisie
- **WHEN** l'utilisateur choisit `km` pour les distances
- **THEN** l'altitude 1250 s'affiche `1,25` et la portée 12 reste `12`

#### Scenario: Unité déclarée
- **WHEN** `app.json` déclare l'unité affichée `K`
- **THEN** la température 20, en `degC`, s'affiche `293,15` ; si l'utilisateur choisit l'unité du modèle, elle s'affiche `20`

### Requirement: Affichage sans effet sur les données
Changer d'unité affichée SHALL NOT modifier le document, ni rendre une source à enregistrer. Les fichiers de données, les conditions, les contraintes, les valeurs par défaut et les bornes d'un type de donnée SHALL rester dans l'unité du modèle. Les libellés d'objets SHALL NOT être convertis.

#### Scenario: Document inchangé
- **WHEN** l'utilisateur change l'unité des distances
- **THEN** aucune source n'est modifiée, et la sélection, le tri et les filtres restent les mêmes

#### Scenario: Libellé d'un objet
- **WHEN** le libellé d'une station est le gabarit `{nom} - {altitude} m`, et que les distances s'affichent en `km`
- **THEN** le libellé montre toujours l'altitude en mètres

### Requirement: Champ converti
Un champ numérique SHALL montrer sa valeur dans l'unité affichée, et lire ce que l'on y saisit dans cette unité. La valeur lue SHALL être convertie dans l'unité du modèle avec douze chiffres significatifs, puis arrondie à l'entier le plus proche pour un attribut entier. Un texte laissé inchangé SHALL NOT changer la valeur. Une valeur en cours de saisie quand l'unité change SHALL d'abord être lue dans l'ancienne.

#### Scenario: Altitude saisie en kilomètres
- **WHEN** les distances s'affichent en `km`, que l'on saisit `1,3` pour une altitude, entière et en `m`, et que l'on applique
- **THEN** l'altitude enregistrée est 1300

#### Scenario: Température saisie en kelvins
- **WHEN** les températures s'affichent en `K`, et que l'on saisit `293,25` pour une température en `degC`
- **THEN** la valeur est 20,1

#### Scenario: Entier arrondi
- **WHEN** les distances s'affichent en `km`, et que l'on saisit `1,2345` pour une altitude, entière et en `m`
- **THEN** la valeur est 1235, et le champ montre `1,235`

#### Scenario: Champ quitté sans changement
- **WHEN** un angle de 44,123456 `deg` s'affiche en `rad`, que l'on entre dans son champ et que l'on en sort
- **THEN** la copie de travail n'est pas modifiée

### Requirement: Filtre sur une valeur convertie
Le filtre de texte d'une table SHALL porter sur les nombres affichés. Les bornes d'une colonne SHALL se lire et se montrer dans l'unité affichée ; une borne saisie dans une autre unité que celle du modèle, avec au moins six chiffres significatifs, SHALL inclure toutes les valeurs affichées comme elle ; une borne plus courte SHALL valoir exactement ce qui est saisi. Changer d'unité SHALL garder les mêmes lignes.

#### Scenario: Borne en kilomètres
- **WHEN** les distances s'affichent en `km`, et que l'on saisit la borne basse `1,2` pour l'altitude
- **THEN** la table garde les stations à partir de 1200 m

#### Scenario: Maximum recopié
- **WHEN** la plus grande hauteur, de 1234,567 m, s'affiche `1,23457` en `km`, et que l'on saisit cette valeur comme borne haute, ou comme borne basse
- **THEN** sa ligne est gardée

#### Scenario: Borne après un changement d'unité
- **WHEN** une colonne a la borne basse 1200 m, et que l'utilisateur choisit `km`
- **THEN** les lignes gardées sont les mêmes, et la borne se montre `1,2`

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

### Requirement: Unité imposée
Un champ ou une colonne qui déclare `unit` SHALL montrer et lire ses valeurs dans cette unité, quels que soient l'unité déclarée pour la grandeur et le choix du menu des unités. Son libellé ou son en-tête SHALL montrer cette unité.

#### Scenario: Colonne en kilomètres
- **WHEN** la colonne `altitude`, en `m` dans le modèle, déclare `"unit": "km"`, et que l'utilisateur choisit `NM` pour les distances
- **THEN** l'altitude 1250 s'affiche `1,25`, et l'en-tête se termine par `(km)`

#### Scenario: Saisie dans l'unité imposée
- **WHEN** le champ `altitude` déclare `"unit": "km"`, que l'on y saisit `1,3` et que l'on applique
- **THEN** l'altitude enregistrée est 1300

#### Scenario: Deux vues de la même altitude
- **WHEN** le champ `altitude` déclare `"unit": "km"`, et la colonne `altitude` ne déclare rien
- **THEN** le champ est en kilomètres, et la colonne suit le menu des unités

### Requirement: Nombre de décimales
Un champ ou une colonne qui déclare `decimals` SHALL montrer ses nombres, entiers compris, avec ce nombre exact de décimales, zéros compris, après conversion. Une valeur décrite SHALL garder son texte. L'arrondi SHALL NOT changer la valeur, ni celle que lisent le tri, les conditions et les styles.

#### Scenario: Zéros gardés
- **WHEN** une colonne en `km` déclare `"decimals": 2`, et que l'altitude est de 1200 m
- **THEN** la cellule montre `1,20`

#### Scenario: Tri des valeurs réelles
- **WHEN** on trie, en ordre croissant, une colonne à une décimale qui contient 20,14 puis 20,12
- **THEN** 20,12 vient avant 20,14, les deux cellules montrant `20,1`

#### Scenario: Entier saisi avec ses zéros
- **WHEN** un champ entier déclare `"decimals": 2`, et que l'on y saisit `1300,00`
- **THEN** la valeur lue est 1300 ; `1300,5` n'est pas un entier, et le champ reprend sa valeur

#### Scenario: Zéro sans signe
- **WHEN** la valeur -0,04 s'affiche avec une décimale
- **THEN** la cellule montre `0,0`

#### Scenario: Unité dans la cellule
- **WHEN** la colonne `valeur`, qui lit son unité sur le capteur, déclare `"decimals": 1`, et qu'un relevé vaut 20 `degC`
- **THEN** la cellule montre `20,0 °C`

### Requirement: Borne d'une colonne arrondie
Une borne saisie avec autant de décimales que la colonne en montre SHALL garder toutes les valeurs affichées comme elle ; une borne plus courte ou plus longue SHALL valoir exactement ce qui est saisi. Le filtre SHALL proposer la plus petite et la plus grande valeur telles que les cellules les montrent, et montrer une borne posée avec les décimales de la colonne si elle garde ainsi son effet.

#### Scenario: Borne recopiée
- **WHEN** une colonne en `km` à deux décimales montre `1,23` pour 1225 m et pour 1234 m, et que l'on saisit `1,23` comme borne basse, puis comme borne haute
- **THEN** les deux lignes sont gardées à chaque fois

#### Scenario: Borne plus courte
- **WHEN** la même colonne a pour borne basse `1,2`
- **THEN** une altitude de 1199 m, affichée `1,20`, n'est pas gardée

#### Scenario: Borne rouverte
- **WHEN** la borne basse `1,23` est posée, et que l'on ferme puis rouvre le filtre
- **THEN** la borne se montre `1,23`

### Requirement: Valeur d'origine au survol
Au survol d'une cellule de table ou d'un champ numérique, l'infobulle SHALL montrer, pour une valeur convertie, sa valeur sans arrondi suivie de celle du modèle entre parenthèses, chacune avec son unité ; pour une valeur que les décimales ont changée, sans conversion, sa valeur sans arrondi avec son unité. Sinon, il n'y a pas d'infobulle.

#### Scenario: Valeur convertie et arrondie
- **WHEN** on survole l'altitude 1234 m, affichée `1,23` en `km` à deux décimales
- **THEN** l'infobulle est `1,234 km (1234 m)`

#### Scenario: Valeur arrondie seulement
- **WHEN** on survole la température 20,14 `degC`, affichée `20,1`
- **THEN** l'infobulle est `20,14 °C`

#### Scenario: Valeur affichée au complet
- **WHEN** on survole l'altitude 1250 m, affichée en mètres sans décimales déclarées
- **THEN** il n'y a pas d'infobulle

### Requirement: Grandeur des coordonnées
Les attributs dont le type de donnée déclare `coordinate` SHALL former une grandeur à part, `coordinate`, aux unités `deg`, `rad` et `dms`. Choisir une unité d'angle SHALL NOT changer l'affichage des coordonnées, ni l'inverse. Le menu des unités SHALL la montrer, « Coordonnées » en français, « Coordinates » en anglais, si le modèle a une coordonnée.

#### Scenario: Angles séparés
- **WHEN** le modèle a une latitude et un azimut en `deg`, et que l'utilisateur choisit `DMS` pour les coordonnées
- **THEN** la latitude 48,4442 s'affiche `48°26'39,12" N`, et l'azimut 181,5 reste `181,5`

#### Scenario: Radians
- **WHEN** l'utilisateur choisit `rad` pour les coordonnées
- **THEN** la latitude 48,4442 s'affiche `0,845511`

#### Scenario: Menu des coordonnées
- **WHEN** l'application est en français
- **THEN** le menu des unités montre `Coordonnées`, qui propose `Celle du modèle`, `°`, `rad` et `DMS`

### Requirement: Écriture en degrés, minutes et secondes
En `dms`, une coordonnée SHALL s'écrire avec ses degrés, ses minutes et ses secondes sur deux chiffres, puis son hémisphère : `N` ou `S` pour une latitude, `E` ou `W` pour une longitude, dans les deux langues. Zéro SHALL s'écrire `N` ou `E`. Les secondes et les minutes SHALL rester sous 60 après l'arrondi. Le libellé d'un champ ou d'une colonne en `dms` SHALL NOT porter d'unité.

#### Scenario: Longitude ouest
- **WHEN** la longitude -4,4122 s'affiche en `dms`, en français
- **THEN** le texte est `4°24'43,92" W`

#### Scenario: Zéros
- **WHEN** la longitude -4,085 s'affiche en `dms`
- **THEN** le texte est `4°05'06" W`

#### Scenario: Arrondi des secondes
- **WHEN** la latitude 47,99999999 s'affiche en `dms`
- **THEN** le texte est `48°00'00" N`

#### Scenario: Libellé sans unité
- **WHEN** une colonne `Latitude (°)` passe en `dms`
- **THEN** son en-tête est `Latitude`

### Requirement: Saisie d'une coordonnée
Un champ en `dms` SHALL accepter des degrés seuls, des degrés et des minutes, ou les trois, séparés par leurs symboles ou par des espaces, les décimales étant permises sur le dernier nombre. Le sens SHALL se donner par une lettre de l'hémisphère, sans égard à la casse, `O` valant `W`, ou par un signe, jamais par les deux. Des minutes ou des secondes de 60 et plus, et une lettre de l'autre coordonnée, SHALL être illisibles. La valeur SHALL être enregistrée dans l'unité du modèle.

#### Scenario: Écriture affichée
- **WHEN** on saisit `48°26'39,12" N` pour une latitude en `deg`
- **THEN** la valeur est 48,4442

#### Scenario: Espaces
- **WHEN** on saisit `4 24 43,92 o` pour une longitude en `deg`
- **THEN** la valeur est -4,4122

#### Scenario: Degrés décimaux
- **WHEN** on saisit `-4,4122` pour une longitude affichée en `dms`
- **THEN** la valeur est -4,4122, et le champ montre `4°24'43,92" W`

#### Scenario: Minutes impossibles
- **WHEN** on saisit `48°75' N`
- **THEN** le texte est abandonné, et la valeur ne change pas

#### Scenario: Mauvais hémisphère
- **WHEN** on saisit `48°26' E` pour une latitude
- **THEN** le texte est abandonné, et la valeur ne change pas

### Requirement: Précision des secondes
En `dms`, un nombre de décimales déclaré SHALL donner aux secondes trois décimales de moins, sans descendre sous zéro, zéros compris. Sans lui, les secondes SHALL avoir deux décimales au plus, sans zéros inutiles. Un champ que l'on modifie et l'infobulle SHALL en montrer jusqu'à quatre.

#### Scenario: Quatre décimales de degré
- **WHEN** une colonne de latitudes déclare `"decimals": 4` et s'affiche en `dms`
- **THEN** 48,4442 s'affiche `48°26'39,1" N`

#### Scenario: Infobulle
- **WHEN** on survole cette cellule
- **THEN** l'infobulle montre `48°26'39,12" N (48,4442 °)`

### Requirement: Bornes d'une coordonnée
Les bornes d'une colonne en `dms` SHALL se lire et se montrer dans cette écriture. Une borne saisie avec ses secondes, et sans plus de décimales que les cellules, SHALL garder toutes les valeurs affichées comme elle.

#### Scenario: Borne recopiée
- **WHEN** une cellule montre `48°26'39,1" N` pour 48,4442, et que l'on saisit ce texte comme borne haute, ou comme borne basse
- **THEN** sa ligne est gardée

#### Scenario: Borne après un changement d'écriture
- **WHEN** une colonne de latitudes a la borne basse 48, et que l'utilisateur choisit `DMS`
- **THEN** les lignes gardées sont les mêmes, et la borne se montre `48°00'00" N`
