# units Specification

## Purpose

Donner un sens aux unités d'un modèle : les reconnaître dans un catalogue de grandeurs, laisser l'utilisateur choisir l'unité dans laquelle une grandeur s'affiche, et convertir à l'affichage et à la saisie sans changer les données.

## Requirements

### Requirement: Catalogue de grandeurs
Ortelia SHALL fournir les grandeurs `angle` (`deg`, `rad`), `distance` (`mm`, `cm`, `m`, `km`, `NM`), `temperature` (`K`, `degC`, `degF`), `duration` (`ms`, `s`, `min`, `h`, `d`) et `area` (`mm2`, `cm2`, `m2`, `ha`, `km2`). Une unité SHALL avoir un nom, celui qu'écrit un modèle, un symbole, et sa conversion vers l'unité de référence de sa grandeur : `référence = valeur × factor + offset`. Le nom d'une unité SHALL être unique dans tout le catalogue, et désigner ainsi sa grandeur.

#### Scenario: Degrés Celsius en kelvins
- **WHEN** on convertit 20 de `degC` en `K`
- **THEN** on obtient 293,15

#### Scenario: Mille marin
- **WHEN** on convertit 1 de `NM` en `km`
- **THEN** on obtient 1,852

#### Scenario: Aller et retour
- **WHEN** on convertit une valeur d'une unité du catalogue dans chaque autre unité de sa grandeur, puis en sens inverse
- **THEN** on retrouve la valeur de départ, à un milliardième près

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
Une entrée `UnitMenus` SHALL montrer un sous-menu par grandeur qu'utilise un attribut du modèle, dans l'ordre du catalogue, sous le libellé de la grandeur dans la langue courante. Un sous-menu SHALL proposer « Celle du modèle », puis le symbole de chaque unité, celle affichée étant cochée. En choisir une SHALL l'appliquer aussitôt à toute l'application. Sans grandeur utilisée, l'entrée SHALL NOT rien montrer.

#### Scenario: Grandeurs du modèle
- **WHEN** le modèle n'a que des distances et des températures, et que l'application est en français
- **THEN** le menu montre `Distance` et `Température` ; `Température` propose `Celle du modèle`, cochée, `K`, `°C` et `°F`

#### Scenario: Unité cochée
- **WHEN** l'utilisateur choisit `km` dans `Distance`
- **THEN** `km` est cochée, et `Celle du modèle` ne l'est plus

#### Scenario: Menu sans grandeur
- **WHEN** un menu ne contient que l'entrée `UnitMenus`, et que le modèle n'a pas d'unité connue
- **THEN** ce menu est grisé
