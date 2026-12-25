# Conception : une bibliothèque d'icônes fournie avec Ortelia

## Context

- La boîte d'images (`image-chooser`, D302 à D312) montre une case par icône déclarée et par SVG du dossier. Choisir un fichier que rien ne désigne le déclare, puis le choisit dans le champ (D305).
- `images::import_image` copie un SVG vérifié sans jamais remplacer un fichier : même contenu, le fichier existant ; autre contenu, `-2`, `-3`….
- Une case porte une `FileImage` (un numéro unique dans le programme, une version, des octets partagés), que l'interface enregistre au premier dessin sous `bytes://ortelia/file/<numéro>-<version>.svg`, l'ancienne version étant oubliée.
- Rien n'est proposé que `app.json` ne déclare : le sélecteur `icone` de l'application de design est déclaré, sa bibliothèque doit l'être aussi.

**Essais faits avant ce changement**

- Huit jeux d'icônes libres rendus en 16 pixels, la taille de l'arbre : les formes pleines (Fluent, Bootstrap) se lisent mieux que les traits fins (Tabler, Lucide, Phosphor).
- Fluent UI System Icons 1.1.348 : 1 794 icônes pleines sont dessinées pour 16 pixels et faites d'un seul tracé, sans couleur propre. Telles quelles, elles sont noires, donc invisibles sur le thème sombre.
- Onze couleurs, trois tailles de pictogramme sur un carré et sur un disque, rendues en 16 pixels sur les deux thèmes : le pictogramme reste lisible à 75 % sur un carré et à 69 % sur un disque ; en dessous, les détails se perdent.
- Fluent n'a ni satellite ni antenne. Material Design Icons (dessins pleins de 24 pixels, un seul tracé) couvre l'espace et l'observation de la Terre, et reste lisible en 16 pixels. Il manquait la constellation, la fauchée, le satellite radar, la trace au sol, le nanosatellite et l'astronaute, dessinés pour Ortelia sur la même grille.
- Aucun de ces jeux n'a les symboles d'UML (héritage, composition, état final, acteur…). Ils sont géométriques : 30 sont dessinés pour Ortelia, avec les pastilles C, A, I et E que PlantUML a rendues familières. Les relations à cardinalité et la machine à états viennent de Material Design Icons.
- Une planche des icônes retenues a écarté les noms trompeurs du jeu d'origine (`doctor` est une croix médicale, `gas` un bidon, `vehicle-trailer` une caravane).

## Goals / Non-Goals

**Goals :**
- Donner une icône à une classe sans posséder un seul SVG, et sans connexion.
- Voir dans la grille l'image exacte qui sera écrite.
- Une image choisie ne dépend plus d'Ortelia : l'application reste un dossier de fichiers ordinaires.

**Non-Goals :**
- Recolorer une image du dossier, composer deux pictogrammes, ajouter une bibliothèque à soi.

## Decisions

### D314. La bibliothèque est déclarée par le sélecteur : `"library": "ortelia:icons"`

```json
{ "_type_": "ImageChooser", "id": "icone", "target": "/application/icons", "class": "Icon",
  "file": "file", "folder": "icons", "library": "ortelia:icons" }
```

La clé est facultative ; sans elle, la boîte est celle d'aujourd'hui, sans onglet. La valeur est un nom réservé, comme `ortelia:metamodel` pour un modèle : un seul est connu, un autre est une erreur située. Un nom plutôt qu'un booléen laisse la place à une autre bibliothèque sans changer la forme de la clé. `app.json` passe au format 0.35.

*Alternative écartée :* un onglet toujours présent. Une application qui choisit la photo d'une personne n'a que faire de 354 pictogrammes, et ce serait un comportement que `app.json` ne dit pas.

### D315. Les données : un fichier par bibliothèque, un tracé par icône (`ortelia-service`)

`crates/ortelia-service/builtin/icons/library.json`, inclus dans l'exécutable (`include_str!`) et lu à la première ouverture de l'onglet (`LazyLock`, l'équivalent d'un singleton initialisé à la demande en Java) :

```json
{ "sources": [ { "id": "fluent", "name": "Fluent UI System Icons",
                 "notice": "(c) 2020 Microsoft Corporation, MIT License" } ],
  "themes": [ { "id": "people", "icons": [
    { "id": "person", "source": "fluent", "size": 16, "path": "M11.5 8…" } ] } ] }
```

L'identifiant est celui du jeu d'origine (`source` : `fluent`, `mdi` ou `ortelia`), en anglais, ce qui permet de retrouver l'original ; il est unique dans la bibliothèque. `size` est le côté du dessin d'origine : 16 pour 296 icônes, 20 pour 25 de Fluent qui n'existent pas en 16, 24 pour les 33 de Material Design Icons ; les deux derniers sont réduits. Ajouter une icône, c'est ajouter une ligne ici et ses noms dans les deux catalogues. La liste retenue est dans `icones.md`, à côté de ce document.

*Alternatives écartées :* 354 fichiers SVG, à lister un par un dans `include_bytes!` ; les 1 794 icônes de Fluent, où l'on chercherait la bonne parmi des dizaines de variantes sans nom français ; un téléchargement, exclu par l'usage hors ligne.

### D316. Les noms sont des textes d'Ortelia, dans un fichier Fluent à part

`locales/fr/icons.ftl` et `locales/en/icons.ftl` :

```
icon-theme-people = Personnes
icon-person = personne
    .keywords = utilisateur, individu
```

Le filtre garde les icônes dont le nom ou les mots-clés, dans la langue courante, ont un mot qui commence par chaque mot tapé : chercher `eau` par simple inclusion, comme dans « Mes images », montrerait aussi le bateau, le tableau et le gâteau. Les mots-clés sont un attribut Fluent du message, facultatif. Le fichier est lu à la première ouverture de l'onglet, et non avec les autres catalogues : le mode run n'en a pas besoin. Un test compare les icônes, les thèmes et les messages dans les deux langues, et refuse deux noms égaux ou deux noms qui donneraient le même fichier.

*Alternative écartée :* les noms dans `library.json` : `ortelia-service` aurait des textes affichés, que la règle du projet réserve aux catalogues.

### D317. L'image écrite est un SVG ordinaire

`library::svg(icône, couleur, fond)` donne le texte du fichier :

```xml
<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16">
  <!-- "person" of Fluent UI System Icons, (c) 2020 Microsoft Corporation, MIT License, modified for Ortelia -->
  <circle cx="8" cy="8" r="8" fill="#2f7fd6"/>
  <path transform="translate(2.5 2.5) scale(0.6875)" fill="#ffffff" d="M11.5 8…"/>
</svg>
```

Aucun fond : le pictogramme entier, de la couleur choisie. Carré : 16 × 16 aux coins arrondis de 3, pictogramme à 75 %. Disque : pictogramme à 68,75 %, soit 11 pixels. Le même texte donne toujours les mêmes octets, donc choisir deux fois la même icône ne crée qu'un fichier.

### D318. Une seule couleur ; le pictogramme s'adapte au fond

La couleur choisie est celle du pictogramme sans fond, et celle du fond sinon. Sur un fond, le pictogramme est blanc si son contraste (formule des WCAG) est d'au moins 3, sinon presque noir (`#1b1b1b`). Les onze couleurs proposées ont un contraste d'au moins 3 avec les fonds des deux thèmes ; un test le garde.

| bleu | cyan | vert | olive | ocre | orange | rouge | rose | violet | brun | gris |
|---|---|---|---|---|---|---|---|---|---|---|
| `#2f7fd6` | `#0e8ea6` | `#2f9a57` | `#7d9410` | `#b5850c` | `#d9691e` | `#d64545` | `#cf4a98` | `#9161d3` | `#a0714a` | `#7f8893` |

Un champ montre le code de la couleur et en accepte un autre, avec ou sans `#` (la couleur d'une charte). Un code illisible est signalé et grise « Choisir » ; les cases gardent la dernière couleur valide.

*Alternatives écartées :* deux couleurs à choisir (plus de réglages, et des couples illisibles) ; le sélecteur de couleur d'egui, aux textes en anglais dans la bibliothèque, et qui propose surtout des couleurs illisibles sur l'un des thèmes.

### D319. La boîte a deux onglets

« Mes images » est la boîte d'aujourd'hui. « Bibliothèque » a les mêmes cases, le même filtre, dont le texte est gardé d'un onglet à l'autre, la liste des thèmes, la couleur et le fond ; « Importer un fichier… » et « Modifier… », qui agissent sur le dossier, n'y sont pas. La boîte s'ouvre sur « Mes images », où se voit la valeur actuelle, ou sur « Bibliothèque » si « Mes images » n'a aucune case : c'est le cas d'une application neuve. Chaque onglet a sa case sélectionnée, et « Choisir » vaut pour l'onglet montré.

L'état reste dans `image_chooser` ; la partie propre à la bibliothèque (thème, couleur, fond, icônes montrées) va dans un sous-module `image_chooser::library`. La couleur, le fond et le thème sont gardés d'une ouverture à l'autre par `AppState`, pour refaire une série d'icônes du même style, et oubliés quand l'application se ferme : ils ne vont pas dans `app.session.json`.

### D320. Choisir : écrire, puis suivre le chemin d'un fichier du dossier

« Choisir » écrit le SVG dans le dossier par la fonction qui copie une image importée, dont on sépare la lecture de l'écriture (`images::add_image(nom, octets, dossier)`), relit la liste des cases, puis répond avec celle du fichier obtenu. Le reste est inchangé (D305, D306) : une image que rien ne désigne est déclarée ; si la même image est déjà déclarée, son icône est choisie, sans doublon ; un attribut texte reçoit le chemin. Un échec d'écriture s'affiche dans la boîte, qui reste ouverte.

Le fichier porte le nom de l'icône dans la langue courante, en minuscules, sans accent, les ligatures déployées et tout autre signe remplacé par `-` : `boite-a-outils.svg`, `oeil.svg`. L'identifiant de l'icône en vient, comme pour un fichier importé. Une autre couleur de la même icône s'appelle donc `personne-2`.

### D321. La case montre le SVG qui sera écrit

Une case de la bibliothèque donne une `FileImage` : un numéro par icône, attribué à son premier dessin, une version qui augmente quand la couleur ou le fond change, et les octets de `library::svg`. L'interface dessine donc ces cases sans code nouveau, et oublie d'elle-même l'ancienne version. Seules les rangées visibles sont construites et tramées : environ 25 petits tracés par changement de couleur.

*Alternative écartée :* une seule texture blanche par icône, teintée par `Image::tint`, le fond étant peint par l'interface : la géométrie des fonds serait écrite deux fois, dans le service et dans l'interface, et l'aperçu pourrait mentir.

### D322. Les images de la boîte sont libérées à sa fermeture

Une image de 32 points occupe 16 Ko à l'échelle 2 : moins de 6 Mo pour toute la bibliothèque, mais 160 Mo pour un dossier de dix mille SVG, aujourd'hui gardés jusqu'à la fermeture d'Ortelia. L'interface retient les images que la boîte a dessinées et, à l'image qui suit sa fermeture, les oublie (`Context::forget_image` d'egui 0.37, qui libère les octets et les textures de toutes les tailles). Une image encore montrée ailleurs, dans l'arbre par exemple, est enregistrée de nouveau à l'image suivante. Les octets des fichiers, environ 1 Ko chacun, restent dans le cache `ImageFiles` de la présentation, qui évite de les relire.

### D323. La provenance est dite

Les licences MIT et Apache 2.0 demandent que leur texte accompagne les copies, et la seconde que les modifications soient dites. `builtin/icons/NOTICE.txt`, inclus dans l'exécutable, donne la notice de chaque jeu ; `LICENSE-FLUENT`, à côté, est le texte de la licence MIT de Fluent, et celui de la licence Apache 2.0, déjà à la racine du dépôt (`LICENSE-APACHE`), y est inclus aussi. L'onglet montre une ligne qui cite les jeux, les notices en infobulle, le texte des licences au clic (egui ferme une infobulle dès que l'on tourne la molette : un texte long n'y tient pas) ; chaque SVG écrit porte en commentaire le jeu, l'icône, la notice et, pour un dessin d'un autre jeu, `modified for Ortelia`. Un dessin d'Ortelia suit les licences du projet. Le `README.md` cite les jeux à côté de ces licences.

## Risks / Trade-offs

- [Un nom d'icône ne correspond pas à ce que l'utilisateur cherche] → mots-clés dans les deux langues, liste des thèmes, et planche relue avant de coder ; un nom se corrige dans un fichier de textes.
- [`personne-2`, `personne-3` pour la même icône en plusieurs couleurs] → le nœud « Icône » permet de renommer l'identifiant ; un nom qui porterait la couleur serait faux dès que l'on modifie l'image.
- [Une image choisie puis abandonnée reste dans le dossier] → comme pour un import (D307) : elle se retrouve dans « Mes images », et Ortelia n'efface jamais une image.
- [Les icônes réduites de 20 ou de 24 à 16 sont un peu moins nettes] → 58 icônes sur 354, regardées sur la planche avec et sans fond.
- [La licence de Material Design Icons réserve le cas d'icônes redistribuées sous leur propre licence] → les 33 icônes retenues sont vérifiées une à une à l'extraction ; une icône douteuse est redessinée.
- [Oublier une image encore dessinée la fait scintiller] → l'image est tramée dès l'image suivante, ses octets étant en mémoire (chargeur synchrone) ; un test le vérifie.
- [Une nouvelle version d'un jeu change un dessin] → les données sont figées dans le dépôt ; les images déjà choisies sont des fichiers de l'application.
