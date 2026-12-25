# image-chooser Specification

## Purpose

Choisir pour un champ une image d'un dossier, dans une boîte qui montre les images : l'objet qui désigne l'image, déclaré au besoin, ou le chemin de son fichier ; importer une image dans ce dossier, et l'ouvrir dans un autre programme.

## Requirements

### Requirement: Ouverture de la boîte d'images
Le bouton de choix d'un champ dont le descripteur cite un sélecteur `ImageChooser` SHALL ouvrir la boîte d'images de ce sélecteur. Elle a pour titre le libellé du champ. La case de la valeur actuelle du champ, dans la copie de travail, SHALL être sélectionnée et montrée ; sans valeur, ou si aucune case ne lui correspond, aucune case n'est sélectionnée. Tant que la boîte est ouverte, le reste de la fenêtre ne reçoit aucune interaction.

#### Scenario: Icône par défaut
- **WHEN** l'annuaire est en mode design, que l'on sélectionne la section icône de la présentation de `Personne`, puis que l'on clique sur le bouton de choix du champ `Icône par défaut`
- **THEN** la boîte d'images s'ouvre, de titre `Icône par défaut`, avec les cases `annuaire` et `personne`, et `personne` est sélectionnée

#### Scenario: Champ sans valeur
- **WHEN** l'on ouvre la boîte du champ `Icône` d'une décoration neuve
- **THEN** aucune case n'est sélectionnée, et « Choisir » est grisé

### Requirement: Dossier des images
Le dossier d'un sélecteur SHALL être relatif au dossier du fichier de la source qui tient sa liste, comme la valeur de l'attribut du fichier de chaque objet. Un dossier absent SHALL être traité comme un dossier vide. Un chemin écrit dans le document SHALL séparer ses parties par `/`, sur tout système.

#### Scenario: Application neuve
- **WHEN** une application n'a pas de dossier `icons`, et que l'on ouvre la boîte d'images d'un champ
- **THEN** la boîte n'a aucune case, et « Importer un fichier… » est actif

#### Scenario: Dossier de la source
- **WHEN** un sélecteur de dossier `photos` a pour liste celle d'une source dont le fichier est `donnees/personnes.json`
- **THEN** la boîte montre les images du dossier `donnees/photos`

### Requirement: Cases de la boîte d'images
La boîte SHALL montrer une case par objet de la liste, de la classe du sélecteur, qui a un identifiant et un fichier, et une case par fichier d'extension `.svg` du dossier, sans distinction de casse, qu'aucun de ces objets ne désigne. Une case a pour nom l'identifiant de l'objet, sinon le nom du fichier sans extension, et le chemin du fichier en infobulle. Les cases SHALL être triées par nom, sans tenir compte de la casse ni des accents. Les sous-dossiers MUST NOT être parcourus.

#### Scenario: Fichier non déclaré
- **WHEN** dans une copie de l'annuaire, le dossier `icons` reçoit `essai.svg`, un SVG valide, et que l'on ouvre la boîte d'images
- **THEN** ses cases sont, dans l'ordre, `annuaire`, `essai` et `personne`

#### Scenario: Objet au fichier rangé ailleurs
- **WHEN** l'icône `station` de la configuration a pour fichier `autres/station.svg`
- **THEN** la boîte a une case `station`, qui montre cette image

#### Scenario: Autre fichier du dossier
- **WHEN** le dossier `icons` contient `notes.txt` et le sous-dossier `vieux`, qui contient `ancien.svg`
- **THEN** la boîte n'a de case ni pour l'un ni pour l'autre

### Requirement: Image illisible
Un fichier absent, illisible ou qui n'est pas un SVG valide SHALL garder sa case, sans image, avec la raison en infobulle, et MUST NOT être choisissable.

#### Scenario: Fichier qui n'est pas un SVG
- **WHEN** `icons/faux.svg` contient `pas du svg`, et que l'on clique sur la case `faux`
- **THEN** « Choisir » est grisé, et l'infobulle de la case dit que le fichier n'est pas un SVG valide

### Requirement: Filtre de la boîte d'images
La boîte SHALL avoir un filtre, qui ne garde que les cases dont le nom contient le texte tapé, sans tenir compte de la casse ni des accents. Une case que le filtre cache MUST NOT rester sélectionnée. Le filtre SHALL être vide à chaque ouverture.

#### Scenario: Filtre sur le nom
- **WHEN** la boîte a les cases `annuaire`, `essai` et `personne`, et que l'on tape `PERS`
- **THEN** elle ne montre que `personne`

#### Scenario: Sélection cachée
- **WHEN** `personne` est sélectionnée, et que l'on tape `ess`
- **THEN** aucune case n'est sélectionnée, et « Choisir » est grisé

### Requirement: Sélection dans la boîte d'images
Un clic sur une case SHALL la sélectionner, seule. « Choisir » SHALL être actif seulement si la case sélectionnée est choisissable. Un double-clic sur une case choisissable vaut « Choisir ».

#### Scenario: Double-clic
- **WHEN** l'on double-clique sur la case `annuaire`
- **THEN** la boîte se ferme, et la réponse est donnée comme par « Choisir »

### Requirement: Objet choisi pour une référence
Pour un champ qui montre une référence, « Choisir » SHALL y choisir l'objet de la case, comme dans la liste d'une référence, et fermer la boîte. Le reste de la saisie en cours SHALL être gardé. Le document ne change pas avant Appliquer. Un objet égal à la valeur actuelle ne modifie pas la copie de travail.

#### Scenario: Autre icône déclarée
- **WHEN** dans la boîte du champ `Icône par défaut` de `Personne`, on choisit `annuaire`, puis que l'on applique
- **THEN** avant d'appliquer, le document n'a pas changé ; après, l'icône par défaut de `Personne` est `annuaire`

#### Scenario: Même icône
- **WHEN** dans la même boîte, on choisit `personne`
- **THEN** le formulaire n'est pas modifié

### Requirement: Image déclarée par son choix
Pour un champ qui montre une référence, choisir une case sans objet SHALL ajouter à la fin de la liste du sélecteur, dans une transaction propre, un objet de sa classe dont l'attribut du fichier est le chemin de l'image, puis le choisir dans le champ. Son identifiant SHALL être le nom du fichier sans extension, chaque `.` remplacé par `-`, suivi de `-2`, `-3` et ainsi de suite s'il est déjà pris parmi les objets que la même référence peut désigner. Annuler ensuite le formulaire MUST NOT retirer l'objet.

#### Scenario: Fichier choisi puis appliqué
- **WHEN** `icons/essai.svg` n'est désigné par aucune icône, que l'on choisit la case `essai` pour l'icône par défaut de `Personne`, puis que l'on applique
- **THEN** la configuration finit sa liste d'icônes par l'icône `essai`, de fichier `icons/essai.svg`, et `Personne` a cette icône par défaut

#### Scenario: Identifiant déjà pris
- **WHEN** l'icône `station` a pour fichier `autres/station.svg`, et que l'on choisit l'image `icons/station.svg`, que rien ne désigne
- **THEN** l'icône ajoutée a l'identifiant `station-2`

#### Scenario: Point dans le nom du fichier
- **WHEN** l'on choisit l'image `icons/pompe.v2.svg`, que rien ne désigne
- **THEN** l'icône ajoutée a l'identifiant `pompe-v2`

#### Scenario: Formulaire annulé
- **WHEN** l'on choisit la case `essai`, puis que l'on clique sur « Annuler » sous le formulaire
- **THEN** l'icône `essai` reste déclarée, avec l'avertissement d'une icône inutilisée, et `Personne` garde l'icône `personne`

### Requirement: Chemin choisi pour un texte
Pour un champ qui montre un attribut texte, « Choisir » SHALL y écrire le chemin du fichier de la case, et MUST NOT ajouter d'objet.

#### Scenario: Fichier d'une icône
- **WHEN** l'icône `personne` est montrée dans son formulaire, et que l'on choisit la case `essai` dans la boîte de son champ `Fichier`
- **THEN** le champ vaut `icons/essai.svg`, le formulaire est modifié, et la configuration n'a pas de nouvelle icône

### Requirement: Importer un fichier
« Importer un fichier… » SHALL demander un fichier SVG (voir `file-chooser`), puis le copier aussitôt dans le dossier du sélecteur, créé au besoin, et sélectionner sa case, le filtre étant effacé. Un fichier existant MUST NOT être remplacé : si le nom est pris par un contenu différent, la copie SHALL avoir le nom suivi de `-2`, `-3` et ainsi de suite ; par un contenu identique, ou si le fichier choisi est déjà dans le dossier, rien n'est copié et la case du fichier existant est sélectionnée. La copie seule MUST NOT modifier le document. Une demande annulée ne change rien.

#### Scenario: Image importée
- **WHEN** l'on importe `station.svg`, un SVG valide d'un autre dossier
- **THEN** `icons/station.svg` existe avec le même contenu, la case `station` est sélectionnée, et la configuration n'est pas modifiée

#### Scenario: Nom pris par une autre image
- **WHEN** l'on importe un `personne.svg` différent de `icons/personne.svg`
- **THEN** `icons/personne.svg` est inchangé, l'image est copiée dans `icons/personne-2.svg`, et sa case est sélectionnée

#### Scenario: Image déjà là
- **WHEN** l'on importe une copie de `icons/personne.svg` prise dans un autre dossier
- **THEN** aucun fichier n'est ajouté, et la case `personne` est sélectionnée

#### Scenario: Dossier créé
- **WHEN** l'application n'a pas de dossier `icons`, et que l'on importe `station.svg`
- **THEN** le dossier est créé et contient `station.svg`

### Requirement: Import refusé
Un fichier illisible, qui n'est pas un SVG valide, ou qui ne peut pas être copié SHALL laisser la boîte ouverte, avec un message qui cite le nom du fichier et la raison. Aucun fichier ne reste alors dans le dossier. Le message SHALL disparaître à l'action suivante dans la boîte.

#### Scenario: Fichier qui n'est pas un SVG
- **WHEN** l'on importe `photo.svg`, qui contient `pas du svg`
- **THEN** rien n'est copié, et la boîte montre un message qui cite `photo.svg`

### Requirement: Ouvrir une image dans un autre programme
« Modifier… » SHALL demander l'ouverture du fichier de la case sélectionnée dans un autre programme, choisi par l'utilisateur sous Windows, celui du système sous Linux. Le bouton SHALL être grisé sans case sélectionnée, si le fichier n'existe pas, ou si son extension n'est pas `svg` : un objet peut désigner n'importe quel fichier, et un programme MUST NOT être lancé ainsi. La boîte reste ouverte, et Ortelia n'attend pas la fin du programme. Un lancement impossible SHALL être dit dans la boîte.

#### Scenario: Demande d'ouverture
- **WHEN** la case `personne` est sélectionnée, et que l'on clique sur « Modifier… »
- **THEN** la présentation demande l'ouverture de `icons/personne.svg`, une fois, et la boîte reste ouverte

#### Scenario: Fichier qui n'est pas une image
- **WHEN** l'on sélectionne la case d'un objet dont le fichier est `photos/setup.bat`, qui existe
- **THEN** « Modifier… » est grisé, et aucune ouverture n'est demandée

#### Scenario: Lancement impossible
- **WHEN** le programme ne peut pas être lancé
- **THEN** la boîte montre un message qui cite `personne.svg`

### Requirement: Images de la boîte relues
Quand une fenêtre d'Ortelia reprend le focus, la boîte ouverte SHALL relire le contenu du dossier et les images changées, en gardant le filtre et la case sélectionnée si son fichier ou son objet existe encore.

#### Scenario: Image ajoutée par un autre programme
- **WHEN** la boîte est ouverte, que `icons/vanne.svg` est créé, puis que la fenêtre reprend le focus
- **THEN** la boîte a une case `vanne`, et la case sélectionnée n'a pas changé

### Requirement: Annuler la boîte d'images
« Annuler », la touche Échap ou un clic hors de la boîte SHALL la fermer sans changer le champ ni le document. Une image importée reste dans le dossier.

#### Scenario: Annuler après un import
- **WHEN** l'on importe `station.svg`, puis que l'on clique sur « Annuler »
- **THEN** le champ garde sa valeur, le formulaire n'est pas modifié, et `icons/station.svg` existe

### Requirement: Affichage de la boîte d'images
L'interface SHALL dessiner la boîte comme une boîte modale qui montre le filtre, les cases en grille, chacune avec son image, dans un carré de 32 points et sans la déformer, et son nom dessous, puis « Importer un fichier… », « Modifier… », « Choisir » et « Annuler ». La case sélectionnée est en surbrillance. Seules les rangées visibles SHALL être dessinées. Chaque case SHALL être nommée pour l'accessibilité, et dire si elle est sélectionnée. Les cases, leurs textes et l'état des boutons viennent de la présentation, et chaque interaction est traduite en intention.

#### Scenario: Cases de la boîte
- **WHEN** la boîte du champ `Icône par défaut` de `Personne` est ouverte
- **THEN** l'interface montre une image et un nom pour `annuaire` et pour `personne`, cette dernière en surbrillance

#### Scenario: Image plus large que haute
- **WHEN** une image du dossier est quatre fois plus large que haute
- **THEN** elle est dessinée sur 32 points de large et 8 de haut

#### Scenario: Clic sur une case
- **WHEN** l'on clique sur la case `annuaire`
- **THEN** l'interface émet l'intention qui sélectionne cette case, et rien d'autre
