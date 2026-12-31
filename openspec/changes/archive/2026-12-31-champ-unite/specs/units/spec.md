## ADDED Requirements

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
