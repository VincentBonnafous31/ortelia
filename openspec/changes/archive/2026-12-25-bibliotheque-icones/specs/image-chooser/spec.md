## ADDED Requirements

### Requirement: Onglets de la boîte d'images
Quand le sélecteur déclare une bibliothèque (`library`), la boîte SHALL avoir deux onglets : « Mes images », les cases des objets et du dossier, et « Bibliothèque », les icônes de cette bibliothèque (voir `icon-library`). Elle SHALL s'ouvrir sur « Mes images », ou sur « Bibliothèque » si « Mes images » n'a aucune case. Chaque onglet SHALL garder sa case sélectionnée, et « Choisir » vaut pour l'onglet montré. Le texte du filtre SHALL être gardé d'un onglet à l'autre. Sans bibliothèque déclarée, la boîte MUST NOT avoir d'onglet.

#### Scenario: Ouverture sur la valeur actuelle
- **WHEN** l'annuaire est en mode design, et que l'on ouvre la boîte d'images du champ `Icône par défaut` de `Personne`
- **THEN** l'onglet « Mes images » est montré, la case `personne` sélectionnée, et l'onglet « Bibliothèque » est proposé

#### Scenario: Dossier sans image
- **WHEN** l'on ouvre la même boîte dans une application sans dossier `icons`
- **THEN** l'onglet « Bibliothèque » est montré

#### Scenario: Filtre gardé
- **WHEN** l'on tape `usi` dans « Mes images », puis que l'on montre « Bibliothèque »
- **THEN** le filtre vaut encore `usi`, et la case `usine` est montrée

#### Scenario: Sélecteur sans bibliothèque
- **WHEN** l'on ouvre la boîte d'un sélecteur qui ne déclare pas de bibliothèque
- **THEN** elle n'a pas d'onglet, et montre les cases du dossier

### Requirement: Cases de la bibliothèque
L'onglet « Bibliothèque » SHALL montrer une case par icône, dans l'ordre de la bibliothèque, nommée dans la langue courante. L'image d'une case SHALL être exactement celle que « Choisir » écrirait, avec la couleur et le fond choisis. « Importer un fichier… » et « Modifier… » MUST NOT y être proposés.

#### Scenario: Case d'une icône
- **WHEN** l'onglet « Bibliothèque » est montré en français
- **THEN** sa première case est `personne`, et son image est celle de l'icône `person`, de la couleur choisie

#### Scenario: Couleur changée
- **WHEN** l'on choisit la couleur rouge et le fond disque
- **THEN** l'image de chaque case montrée est celle de son icône sur un disque rouge

### Requirement: Filtre et thème de la bibliothèque
L'onglet « Bibliothèque » SHALL avoir une liste des thèmes, « Tous les thèmes » d'abord. Ses cases SHALL être celles des icônes du thème choisi dont le nom ou les mots-clés, dans la langue courante, ont, pour chaque mot du filtre, un mot qui commence par lui, sans tenir compte de la casse ni des accents. Une case cachée MUST NOT rester sélectionnée.

#### Scenario: Mot-clé
- **WHEN** l'on tape `indus` en français, tous les thèmes étant montrés
- **THEN** la case `usine` est montrée

#### Scenario: Plusieurs mots
- **WHEN** l'on tape `sat rad`
- **THEN** la seule case montrée est `satellite radar`

#### Scenario: Mot-clé anglais courant en français
- **WHEN** l'on tape `warning` en français, tous les thèmes étant montrés
- **THEN** la case `avertissement` est montrée

#### Scenario: Début d'un mot
- **WHEN** l'on tape `eau`
- **THEN** les cases `eau` et `goutte` sont montrées, et ni `bateau` ni `tableau` ne le sont

#### Scenario: Thème
- **WHEN** l'on choisit le thème « Transport », le filtre étant vide
- **THEN** les cases sont celles des 12 icônes de ce thème, `voiture` la première

### Requirement: Couleur d'une icône de la bibliothèque
L'onglet « Bibliothèque » SHALL proposer les couleurs de la bibliothèque et un champ qui montre le code de la couleur choisie et en accepte un autre, six chiffres hexadécimaux avec ou sans `#`. Un code illisible SHALL être signalé et griser « Choisir » ; les cases gardent alors la dernière couleur valide.

#### Scenario: Couleur proposée
- **WHEN** l'on clique sur la couleur vert
- **THEN** le champ montre `#2f9a57`, et cette couleur est montrée comme choisie

#### Scenario: Autre couleur
- **WHEN** l'on tape `1A2B3C` dans le champ
- **THEN** les images des cases sont de couleur `#1a2b3c`, et aucune couleur proposée n'est montrée comme choisie

#### Scenario: Code illisible
- **WHEN** une case est sélectionnée, et que l'on tape `#12` dans le champ
- **THEN** le champ est signalé, « Choisir » est grisé, et les images des cases ne changent pas

### Requirement: Fond d'une icône de la bibliothèque
L'onglet « Bibliothèque » SHALL proposer trois fonds : aucun, carré et disque.

#### Scenario: Fond carré
- **WHEN** l'on choisit le fond carré
- **THEN** l'image de chaque case montrée est celle de son icône sur un carré

### Requirement: Réglages de la bibliothèque gardés
Le thème, la couleur et le fond choisis SHALL être retrouvés à l'ouverture suivante de la boîte, tant que l'application qui la montre reste ouverte. À la première ouverture, ce sont tous les thèmes, le bleu, et aucun fond. Ils MUST NOT être écrits dans un fichier.

#### Scenario: Série d'icônes
- **WHEN** l'on choisit la couleur orange et le fond disque, que l'on ferme la boîte, puis que l'on ouvre celle d'un autre champ
- **THEN** son onglet « Bibliothèque » a la couleur orange et le fond disque

### Requirement: Icône de la bibliothèque choisie
« Choisir », ou un double-clic sur une case, SHALL écrire l'image de la case dans le dossier du sélecteur, créé au besoin, sous le nom de fichier de l'icône (voir `icon-library`), puis la choisir dans le champ comme la case d'un fichier du dossier : pour une référence, l'objet qui désigne cette image, déclaré s'il n'y en a pas ; pour un texte, le chemin du fichier. Un fichier existant MUST NOT être remplacé, selon la règle de « Importer un fichier ». Une image qui ne peut pas être écrite SHALL laisser la boîte ouverte, avec un message qui cite le nom du fichier et la raison, le document étant inchangé.

#### Scenario: Icône choisie pour une classe
- **WHEN** dans une copie de l'annuaire, on choisit `usine`, de couleur rouge, pour l'icône par défaut de `Personne`, puis que l'on applique
- **THEN** `icons/usine.svg` existe et contient l'image rouge, la configuration finit sa liste d'icônes par l'icône `usine`, de ce fichier, et `Personne` a cette icône par défaut

#### Scenario: Même icône choisie deux fois
- **WHEN** l'on choisit de nouveau `usine`, de la même couleur et du même fond, pour un autre champ
- **THEN** aucun fichier ni aucune icône n'est ajouté, et le champ désigne l'icône `usine`

#### Scenario: Nom pris par une autre image
- **WHEN** l'on choisit `personne` dans la bibliothèque, l'annuaire ayant déjà `icons/personne.svg`, d'un autre dessin
- **THEN** `icons/personne.svg` est inchangé, et l'icône `personne-2`, de fichier `icons/personne-2.svg`, est déclarée et choisie

#### Scenario: Fichier d'une icône
- **WHEN** l'on choisit `usine` dans la boîte du champ `Fichier` d'une icône
- **THEN** le champ vaut `icons/usine.svg`, et la configuration n'a pas de nouvelle icône

#### Scenario: Dossier impossible à créer
- **WHEN** le chemin `icons` de l'application est un fichier, et que l'on choisit `usine`
- **THEN** la boîte reste ouverte, avec un message qui cite `usine.svg`, et la configuration n'est pas modifiée

### Requirement: Affichage de la bibliothèque
L'interface SHALL dessiner, au-dessus des cases, les onglets, le filtre et la liste des thèmes, et au-dessous les couleurs, le champ du code, les fonds et la provenance des icônes, dont les notices sont en infobulle et le texte des licences montré par un clic. Chaque couleur SHALL être nommée pour l'accessibilité, et dire si elle est choisie. La taille de la boîte MUST NOT changer d'un onglet à l'autre. À l'ouverture, et quand le filtre ou le thème change, les cases SHALL être montrées depuis la première, sauf pour montrer la case sélectionnée ; un onglet que l'on retrouve garde sa place. Les textes et les états viennent de la présentation, et chaque interaction est traduite en intention.

#### Scenario: Clic sur un onglet
- **WHEN** l'on clique sur « Bibliothèque »
- **THEN** l'interface émet l'intention qui montre cet onglet, et rien d'autre

#### Scenario: Thème choisi après un défilement
- **WHEN** l'on fait défiler tous les thèmes jusqu'en bas, puis que l'on choisit le thème « Personnes »
- **THEN** la première case montrée est `personne`

#### Scenario: Licences lues
- **WHEN** l'on clique sur la provenance des icônes, puis que l'on appuie sur Échap
- **THEN** le texte des licences MIT et Apache 2.0 est montré, puis caché, et la boîte reste ouverte

#### Scenario: Clic sur une couleur
- **WHEN** l'on clique sur la couleur nommée `rouge`
- **THEN** l'interface émet l'intention qui choisit cette couleur

### Requirement: Images de la boîte libérées
Quand la boîte d'images se ferme, l'interface SHALL libérer les images qu'elle a dessinées. Une image encore montrée ailleurs dans une fenêtre SHALL y rester dessinée.

#### Scenario: Fermeture de la boîte
- **WHEN** l'on ouvre l'onglet « Bibliothèque », puis que l'on ferme la boîte
- **THEN** aucune texture d'une icône de la bibliothèque ne reste chargée

#### Scenario: Image montrée dans l'arbre
- **WHEN** l'arbre montre l'icône `personne`, que l'on ouvre la boîte d'images, puis que l'on la ferme
- **THEN** l'arbre montre toujours cette image

## MODIFIED Requirements

### Requirement: Dossier des images
Le dossier d'un sélecteur SHALL être relatif au dossier du fichier de la source qui tient sa liste, comme la valeur de l'attribut du fichier de chaque objet. Un dossier absent SHALL être traité comme un dossier vide. Un chemin écrit dans le document SHALL séparer ses parties par `/`, sur tout système.

#### Scenario: Application neuve
- **WHEN** une application n'a pas de dossier `icons`, que l'on ouvre la boîte d'images d'un champ, puis que l'on montre « Mes images »
- **THEN** cet onglet n'a aucune case, et « Importer un fichier… » est actif

#### Scenario: Dossier de la source
- **WHEN** un sélecteur de dossier `photos` a pour liste celle d'une source dont le fichier est `donnees/personnes.json`
- **THEN** la boîte montre les images du dossier `donnees/photos`
