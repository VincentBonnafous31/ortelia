## ADDED Requirements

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
