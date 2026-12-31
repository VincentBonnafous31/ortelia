## ADDED Requirements

### Requirement: Place de l'unité d'un champ
L'unité d'un champ numérique d'un formulaire SHALL être montrée selon `unitPlace` : dans le libellé, par défaut ; après la valeur, en texte (`after`) ; dans une liste après la valeur (`list`). Hors du libellé, celui-ci SHALL NOT la montrer. Une valeur sans unité SHALL NOT rien montrer après elle, et une unité que le catalogue ne connaît pas SHALL être montrée en texte, même avec `list`. Dans une table ou une ligne de contenu, l'unité SHALL rester dans l'en-tête ou le libellé, sans liste.

#### Scenario: Unité après la valeur
- **WHEN** le champ `altitude`, en `m`, déclare `"unitPlace": "after"`
- **THEN** son libellé est `Altitude`, et `m` suit la valeur

#### Scenario: Unité inconnue
- **WHEN** le champ `pression` a l'unité `hPa`, absente du catalogue, et déclare `"unitPlace": "list"`
- **THEN** `hPa` suit la valeur, sans liste

#### Scenario: Table d'un formulaire
- **WHEN** une table de contenu a la colonne `valeur`, dont le champ déclare `"unitPlace": "list"`
- **THEN** l'en-tête montre l'unité, et les cellules n'ont pas de liste

### Requirement: Unité choisie dans un champ
La liste d'un champ SHALL proposer « Unité par défaut », puis le symbole de chaque unité de la grandeur, dans l'ordre du catalogue, et montrer celle de la valeur. En choisir une SHALL changer l'affichage et la saisie de ce champ dans cette vue, quel que soit l'objet montré, et de lui seul. « Unité par défaut » SHALL revenir à l'unité imposée, ou à celle du menu des unités. Un texte en cours de saisie SHALL d'abord être lu dans l'ancienne unité. Choisir une unité SHALL NOT modifier la copie de travail, et SHALL rester possible dans une source en lecture seule.

#### Scenario: Un seul champ change
- **WHEN** un formulaire montre l'altitude 1250 et la portée 300, toutes deux en `m` avec une liste, et que l'on choisit `km` dans celle de l'altitude
- **THEN** l'altitude montre `1,25` en `km`, la portée reste `300` en `m`, et Appliquer reste inactif

#### Scenario: Retour à l'unité par défaut
- **WHEN** le champ `altitude` déclare `"unit": "km"`, que l'on choisit `m`, puis « Unité par défaut »
- **THEN** il montre de nouveau des kilomètres

#### Scenario: Autre station
- **WHEN** on choisit `km` pour l'altitude, puis que l'on sélectionne une autre station
- **THEN** son altitude est en kilomètres

#### Scenario: Relevés de deux grandeurs
- **WHEN** le champ `valeur`, qui lit son unité sur le capteur, a une liste, et que l'on choisit `K` devant un relevé en `degC`
- **THEN** les relevés de température se montrent en `K`, et la liste d'un relevé en `m/s` montre `m/s`

#### Scenario: Saisie puis changement d'unité
- **WHEN** on saisit `1300` dans l'altitude, en `m`, puis que l'on choisit `km` sans quitter le champ
- **THEN** le champ montre `1,3`

#### Scenario: Annulation après un changement d'unité
- **WHEN** on revient ensuite dans le champ, et que l'on tape Ctrl+Z
- **THEN** le champ montre toujours `1,3`

#### Scenario: Saisie dans la fiche d'un objet contenu
- **WHEN** la fiche d'une station montre celle de sa balise, que l'on choisit `km` pour sa hauteur, et que l'on y saisit `1,3`
- **THEN** la hauteur enregistrée est 1300

### Requirement: Plusieurs champs d'un même attribut
Un texte saisi SHALL être lu dans l'unité et le format du champ où il est saisi, et SHALL NOT paraître dans un autre champ du même attribut avant d'être lu.

#### Scenario: Deux champs d'un même attribut
- **WHEN** une fiche montre l'altitude en `m` et en `km`, et que l'on saisit `2` dans le second champ
- **THEN** le premier garde sa valeur pendant la saisie, et l'altitude enregistrée est 2000

### Requirement: Valeur au complet pendant la saisie
Un champ numérique qui déclare `decimals` SHALL montrer sa valeur sans arrondi tant qu'il a le focus, et arrondie sinon. Le quitter sans changer son texte SHALL NOT changer la valeur.

#### Scenario: Entrer et sortir
- **WHEN** le champ `altitude`, en `km` à deux décimales, montre `1,23` pour 1234 m, que l'on y entre, puis que l'on en sort
- **THEN** il montre `1,234`, puis `1,23`, et la copie de travail n'est pas modifiée

#### Scenario: Plus de décimales saisies
- **WHEN** on y saisit `1,2375`, que l'on quitte le champ et que l'on applique
- **THEN** il montre `1,24`, et la valeur enregistrée est 1238, l'entier le plus proche de 1237,5
