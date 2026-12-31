## ADDED Requirements

### Requirement: Seuils d'une courbe
Une courbe SHALL tracer une ligne horizontale par seuil, à son niveau dans l'unité de l'axe : la valeur d'un seuil fixe, ou celle de l'attribut lue sur le plus proche conteneur des mesures de la classe `of`. Une valeur sans unité est dans celle des mesures. Un seuil SHALL NOT être tracé si ce conteneur ou cette valeur manque, ni si son unité n'est pas de la grandeur des mesures.

#### Scenario: Seuil fixe
- **WHEN** une courbe a un seuil fixe de 0 `degC`, et que les mesures du capteur vont de -2 à 10 °C
- **THEN** elle trace une ligne au niveau 0

#### Scenario: Limite de chaque capteur
- **WHEN** une courbe a un seuil lu dans `plage_max` de `Thermometre`, et que l'on clique `T1`, de maximum 12, puis `T2`, de maximum 11
- **THEN** la ligne est au niveau 12, puis 11

#### Scenario: Limite changée
- **WHEN** l'on change le maximum de `T1` dans sa fiche
- **THEN** la ligne est au nouveau niveau

#### Scenario: Autre grandeur
- **WHEN** une courbe a un seuil fixe de 0 `degC`, et que le capteur a l'unité `m/s`
- **THEN** elle ne trace aucune ligne

#### Scenario: Unité choisie dans le menu
- **WHEN** l'on choisit `K` pour les températures
- **THEN** le seuil de 0 `degC` est au niveau 273,15

#### Scenario: Seuil dans une autre unité que les mesures
- **WHEN** le seuil fixe vaut 280 `K`, et que le capteur est en `degC`
- **THEN** la ligne est au niveau 6,85

#### Scenario: Attribut sans valeur
- **WHEN** le capteur n'a pas de maximum, ou n'est pas un thermomètre
- **THEN** la courbe ne trace pas ce seuil

### Requirement: Axe étendu à un seuil
L'axe des valeurs SHALL s'étendre pour contenir un seuil, tant qu'il ne dépasse pas deux fois l'axe de la courbe sans seuil : celle-ci garde au moins la moitié de la hauteur. Les seuils SHALL être essayés du plus proche de la courbe au plus lointain. Un seuil hors de l'axe SHALL NOT être tracé.

#### Scenario: Seuil proche
- **WHEN** les mesures de la période vont de 3 à 15, avec un seuil à 0
- **THEN** l'axe descend sous 0, et la ligne est tracée

#### Scenario: Seuil lointain
- **WHEN** les mesures vont de 3 à 15, avec un seuil à 60
- **THEN** l'axe est celui de la courbe sans seuil, et aucune ligne n'est tracée

#### Scenario: Deux seuils
- **WHEN** les mesures vont de 0 à 10, avec un seuil à 18 et un à -5
- **THEN** seule la ligne à -5 est tracée

#### Scenario: Période calme
- **WHEN** les mesures vont de 3 à 15 avec un seuil à 0, et que l'on agrandit une période où elles vont de 14 à 15
- **THEN** l'axe ne descend pas à 0

#### Scenario: Valeurs égales
- **WHEN** toutes les mesures valent 20, avec un seuil à 21,5
- **THEN** la ligne est tracée

### Requirement: Texte d'un seuil
La ligne d'un seuil SHALL porter à son bout son libellé et sa valeur avec son unité, écrite comme dans une table. Le libellé est le texte déclaré, ou celui de l'attribut, dans la langue courante. Une ligne SHALL être tiretée, dans la couleur de son style s'il en a une. Deux textes voisins SHALL NOT se recouvrir tant qu'il y a la place.

#### Scenario: Texte d'un seuil fixe
- **WHEN** le seuil fixe de 0 `degC` a pour texte `Gel`
- **THEN** le texte de sa ligne est `Gel 0 °C`

#### Scenario: Seuil converti
- **WHEN** les mesures sont en `degC` et le seuil fixe `Gel` vaut 100 `degF`
- **THEN** le texte de sa ligne est `Gel 37,7778 °C`

#### Scenario: Texte d'un attribut
- **WHEN** `Thermometre.plage_max` a pour libellé `Maximum`, et vaut 12,5 pour ce capteur, en français
- **THEN** le texte de sa ligne est `Maximum 12,5 °C`

#### Scenario: Deux seuils voisins
- **WHEN** dans un test sans écran, deux lignes sont trop proches pour que leurs textes tiennent l'un au-dessus de l'autre
- **THEN** leurs textes ne se recouvrent pas

### Requirement: Couleur des points d'une courbe
Un point SHALL avoir la couleur du style que la section `style` de sa série donne à son objet (voir « Style choisi pour un objet » de `styles`) : celle du texte, sinon celle du fond. Un style sans couleur laisse le point ordinaire. Un point coloré SHALL toujours être dessiné, même quand la courbe ne marque pas ses points. À la même place de l'écran, la couleur de la première règle SHALL l'emporter. Le repère du pointeur a la couleur de son point.

#### Scenario: Mesure douteuse
- **WHEN** une règle donne un style de couleur `#e07020` aux relevés de qualité `DOUTEUSE`, et que l'un des trois relevés l'est
- **THEN** la courbe donne à dessiner un point de cette couleur, à sa place

#### Scenario: Courbe dense
- **WHEN** 100 000 relevés sont montrés, dont un douteux
- **THEN** son point est donné à dessiner, et les points ordinaires ne le sont pas

#### Scenario: Première règle
- **WHEN** la première règle vise les relevés faux et la seconde les douteux, et qu'il y a de l'un et de l'autre
- **THEN** les points faux sont dessinés après les douteux, donc au-dessus

#### Scenario: Style de fond
- **WHEN** le style ne déclare que `backgroundColor`
- **THEN** le point a cette couleur

#### Scenario: Qualité corrigée
- **WHEN** l'on change la qualité du relevé douteux en `BONNE` dans sa fiche
- **THEN** la courbe n'a plus de point coloré

#### Scenario: Pointeur sur un point coloré
- **WHEN** le pointeur montre la mesure douteuse
- **THEN** son repère a la couleur du point

### Requirement: Points colorés d'un grand nombre de mesures
Les conditions des couleurs SHALL n'être évaluées qu'au calcul des points, une fois par modification du document. Les points d'une même couleur trop proches pour être distingués SHALL être réduits à un seul.

#### Scenario: Tous douteux
- **WHEN** 100 000 relevés douteux sont montrés
- **THEN** le nombre de points à dessiner ne dépend que de la place de la courbe

#### Scenario: Voisins comptés une fois
- **WHEN** une règle compare chaque relevé à ses voisins (`Unique`)
- **THEN** les relevés en double ont sa couleur, et deux images qui se suivent sans modification ne les recomptent pas
