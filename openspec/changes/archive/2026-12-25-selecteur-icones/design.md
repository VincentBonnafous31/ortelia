# Conception : choisir une icône en voyant les images

## Context

- Une icône de `app.json` est un identifiant et un fichier SVG. Dans la fenêtre de design, `Icon` est un nœud de l'arbre avec deux champs de saisie, et sa présentation lui donne une image générique.
- Trois références désignent une `Icon` : `IconSection.default`, `IconRule.icon` et `Decoration.icon`. Leur champ est une liste déroulante.
- Un descripteur de propriété cite déjà un sélecteur (`chooser`, D136), dont le bouton `…` ouvre un arbre, et un créateur (`creator`, D285), dont la boîte ajoute un objet dans sa propre transaction (`Edit::append_draft`, D288).
- `ortelia-service` lit et vérifie les SVG (`icons.rs`, usvg). La vérification de la configuration éditée les relit et garde leurs octets par fichier (`IconCache`) jusqu'au rechargement d'`app.json` : un fichier modifié sur le disque n'est pas vu.
- `ObjectIcon` désigne une icône déclarée par son indice (`IconId`) ; l'interface enregistre les octets sous `bytes://ortelia/icon/<indice>.svg`.
- La boîte de fichier du système est derrière un trait (`FileChooser`, D94), avec une version scriptée pour les tests.

## Goals / Non-Goals

**Goals :**
- Choisir une icône par son image, sans connaître ni son identifiant ni son fichier.
- Des mécanismes génériques, déclarés dans `app.json` : rien de propre aux icônes dans le code.
- Un fichier modifié par un autre programme se voit sans recharger l'application.

**Non-Goals :**
- Bibliothèque, couleur, fond, icônes des colonnes d'une table : changements suivants.
- Surveiller le dossier en continu.

## Decisions

### D302. Un sélecteur a un genre : `TreeChooser` ou `ImageChooser`

`choosers` devient une liste polymorphe par `_type_`. `TreeChooser` reprend les clés d'aujourd'hui ; `ImageChooser` a les siennes :

```json
{ "_type_": "ImageChooser", "id": "icone", "target": "/application/icons", "class": "Icon", "file": "file", "folder": "icons" }
```

- `target` : la liste de contenance qui tient les objets, chemin depuis la racine, comme celle d'un créateur ;
- `class` : la classe des objets, concrète et à identifiant ;
- `file` : l'attribut texte de cette classe qui donne le fichier ;
- `folder` : le dossier des images.

Un descripteur le cite par la clé `chooser`, comme l'autre : même bouton, même place. Dans `ortelia-config`, `ChooserDef` devient un enum de deux variantes, l'équivalent d'une classe abstraite `Chooser` et de ses deux sous-classes, dont le compilateur vérifie que chaque `match` les traite toutes. Une fois vérifiés, les sélecteurs sont rangés par genre (`CheckedApp::choosers`, `image_choosers`), chacun avec son type d'identifiant, et un descripteur en cite un par l'enum `CitedChooser` : le code de l'arbre de choix ne change pas.

*Alternatives écartées :* un widget de champ `IconField` (à répéter dans chaque formulaire et chaque ligne, quand un descripteur vaut partout) ; une troisième clé `imageChooser` à côté de `chooser` et `creator` (un champ aurait trois boutons possibles) ; reconnaître la classe `Icon` dans le code (implicite, et inutilisable pour les données d'une application).

### D303. Les chemins partent du fichier de la source

`folder`, et la valeur de l'attribut du fichier, sont relatifs au dossier du fichier de la source qui tient l'objet : `app.json` pour la configuration, donc comme `icons[].file` aujourd'hui ; `personnes.json` pour une photo de personne. `folder` est un chemin relatif sans `..`. Une source sans emplacement n'a pas de dossier : le bouton est grisé. Le chemin écrit utilise toujours `/`, pour rester lisible sous Windows et sous Linux.

### D304. La grille montre les objets, puis les fichiers que rien ne désigne

Une case par objet de la liste qui a un identifiant et un fichier, et une par fichier `.svg` du dossier qu'aucun d'eux ne désigne ; le tout trié par nom. Le nom est l'identifiant de l'objet, sinon le nom du fichier sans extension. Une icône rangée ailleurs que dans `icons/` a donc sa case, et la valeur actuelle du champ se retrouve toujours. Les sous-dossiers ne sont pas parcourus. Un fichier illisible garde sa case, avec la raison en infobulle, et n'est pas choisissable : le cacher laisserait chercher un fichier que l'on voit dans l'explorateur.

### D305. Choisir un fichier le déclare, dans sa propre transaction

Choisir une case sans objet ajoute à la fin de la liste un objet de la classe du sélecteur, par `Edit::append_draft` comme « Créer » (D288), puis le choisit dans le champ. Son identifiant est le nom du fichier sans extension, `.` remplacé par `-` (D179 refuse le point), suivi de `-2`, `-3`… s'il est pris dans le document. Annuler le formulaire ensuite laisse l'icône déclarée, avec l'avertissement « icône inutilisée » qui existe déjà.

Tant que le formulaire a des changements non appliqués dans un contenu qui comprend la liste, le bouton est grisé, comme celui d'un créateur.

### D306. Une référence reçoit l'objet, un attribut texte reçoit le chemin

Le même sélecteur sert `IconSection.default` (référence) et `Icon.file` (texte). Dans le second cas, choisir écrit le chemin du fichier et ne déclare rien. La réponse passe par les intentions du champ, comme pour les autres boîtes (D138).

### D307. Importer copie tout de suite

« Importer un fichier… » émet une demande de fichier (extension `svg`). Le fichier est lu et vérifié par usvg, puis copié dans le dossier par `fs::create_with`, qui ne remplace jamais un fichier. C'est une exception voulue à la règle « rien n'est écrit avant Enregistrer » : la grille montre un dossier, l'image doit y être. La copie seule ne change pas l'application.

- Nom déjà pris par un fichier au même contenu : rien n'est copié, sa case est sélectionnée.
- Nom pris par un autre contenu : la copie s'appelle `personne-2.svg`.
- Fichier déjà dans le dossier : sa case est sélectionnée.
- Dossier absent : il est créé.

Un échec (fichier illisible, pas un SVG, dossier protégé) s'affiche dans la boîte, qui reste ouverte.

Un SVG peut contenir une image qui est un autre fichier (`<image href="…">`), que usvg et le dessin d'egui lisent d'eux-mêmes, chemin absolu ou de réseau compris : montrer un SVG téléchargé pourrait lire n'importe quel fichier ou joindre un autre ordinateur. Un tel SVG est refusé partout (`ImageError::LinkedFile`), sans suivre le lien ; une image incorporée (`data:`) est acceptée.

*Alternative écartée :* garder l'image en mémoire et l'écrire à Enregistrer. Deux états d'un même dossier à réconcilier, et « Modifier… » n'aurait pas de fichier à ouvrir.

### D308. L'image d'un objet se lit dans un attribut : clé `image` de la section `icon`

`"icon": { "image": "file", "default": "icone" }` : un chemin vers un attribut texte, à travers des références simples, comme le chemin d'un libellé ; le dossier est celui de la source de l'objet qui porte l'attribut, au bout du chemin. Si le fichier se lit, son image est l'icône ; sinon les règles, puis l'icône par défaut s'appliquent. Les décorations se posent par-dessus. Une section peut n'avoir que `image`.

`ObjectIcon.icon` devient `Option<IconImage>`, un enum `Declared(IconId)` ou `File(FileImage)` ; `FileImage` porte un numéro, une version et les octets partagés (`Arc<[u8]>`, un `shared_ptr` vers un tampon constant). L'arbre, les listes, le bandeau et les boîtes passent déjà tous par `ObjectIcon` : ils montrent l'image sans autre changement.

### D309. Un seul cache d'images par application

Le module `images` de `ortelia-presentation` tient `ImageFiles` : par chemin absolu, la date et la taille du fichier, sa version, et ses octets ou son erreur. Il sert à l'icône des objets, à la grille et à la vérification de la configuration, dont il remplace `IconCache`. Un fichier n'est lu qu'à la première fois où on en a besoin : montrer un arbre de 100 000 personnes ne lit que les images des lignes dessinées.

L'icône d'une ligne se calcule pendant le dessin, sur un état en lecture seule : le cache est derrière un `RefCell`, l'équivalent d'un membre `mutable` en C++. Il n'est emprunté que le temps d'une recherche ou d'une lecture, dans un seul fil.

La lecture reste dans `ortelia-service` (module `images` : lire, lister, importer, date et taille), par `builtin::read` pour une image, qui sait lire les fichiers inclus.

### D310. Les images sont relues au retour dans une fenêtre d'Ortelia

Quand une fenêtre d'Ortelia reprend le focus (`Event::WindowFocused(true)` d'egui), l'interface émet `Intent::RefreshImages`. La présentation compare la date et la taille de chaque fichier connu ; un fichier changé est relu, et sa version augmente si ses octets diffèrent. La grille ouverte relit la liste du dossier. En mode design, une image changée relance la vérification de la configuration, et la fenêtre principale suit (`icons_generation`). Quelques dizaines de fichiers : le coût est négligeable, et rien ne tourne en arrière-plan. Un fichier en échec est aussi réessayé à chaque révision (un fichier d'icône ajouté se voit à la modification suivante), et tous sont relus quand une source est rechargée ou remplacée.

`ImageFiles` compte ces changements. La validation porte sur la paire (révision du document, nombre de changements d'images), et l'aperçu retient le numéro de la validation qu'il a suivie : une image relue, quelle qu'en soit la cause, suit le même chemin qu'une modification du document. La configuration du fichier, que l'aperçu reprend à la sortie du mode design, reçoit les mêmes images.

L'interface nomme l'image `bytes://ortelia/file/<numéro>-<version>.svg`, le numéro d'un fichier étant unique dans le programme, donc commun aux deux applications sans les confondre : une nouvelle version est un autre nom, et l'ancienne est oubliée par `forget_image`.

*Alternatives écartées :* surveiller le dossier (crate `notify` : un fil, et des événements en rafale pendant qu'un éditeur écrit) ; relire à chaque image dessinée ; un bouton « Rafraîchir » à penser à cliquer.

### D311. « Modifier… » ouvre l'image dans un programme choisi

Le programme par défaut d'un `.svg` est souvent un navigateur, qui montre l'image sans pouvoir la modifier : c'est le cas du poste de développement. Sous Windows, « Modifier… » ouvre donc la boîte « Ouvrir avec » du système (`rundll32 shell32.dll,OpenAs_RunDLL <fichier>`, le chemin absolu sans guillemets, qui feraient partie du nom), où l'utilisateur choisit Inkscape, le Bloc-notes ou un autre programme. Sous Linux, où cette boîte n'existe pas partout, l'image s'ouvre dans le programme par défaut, par la crate `open` (`xdg-open`, puis `gio`).

La présentation émet une demande (`OpenRequest`, le chemin et un numéro), que l'interface lance une fois, derrière un trait `FileOpener` à côté de `FileChooser` : les tests ont une version scriptée, qui n'ouvre rien. Le lancement se fait sur un fil à part, car la crate `open` attend un quart de seconde pour voir si le programme échoue. Un échec revient par une intention (`Intent::OpenFailed`, remise à l'application de design si la demande est la sienne, comme la réponse d'une boîte de fichier) et s'affiche dans la boîte. Ortelia n'attend pas la fin du programme. Seul un fichier d'extension `svg` s'ouvre : un document peut désigner un script, que le système exécuterait.

*Alternatives écartées :* `ShellExecute` avec le verbe `openas` (demande du code `unsafe`, que le workspace refuse) ; un réglage « programme d'édition » (Ortelia n'a pas encore de réglages) ; le programme par défaut sous Windows aussi.

### D312. État et dessin de la boîte

Le module `image_chooser` de la présentation tient l'état : cases, filtre, case sélectionnée, message, champ d'origine (`Opener`, partagé avec le créateur). C'est une boîte de plus parmi celles d'un champ ; elle suit les mêmes règles (raccourcis coupés, boîte de l'application par-dessus). Le filtre ignore la casse et les accents, comme celui d'une table.

L'interface dessine un `egui::Modal` : le titre (libellé du champ), le filtre, les cases dans une `ScrollArea::vertical` par `show_viewport` (seules les rangées visibles sont dessinées et tramées), puis les boutons. Une case montre l'image à 32 points et le nom, coupé s'il est trop long ; elle est nommée pour l'accessibilité et dit si elle est sélectionnée. Un clic à côté ferme la boîte, comme pour l'arbre de choix : il n'y a pas de saisie à perdre.

### D313. Application de design

- Sélecteur `icone`, cité par les descripteurs de `IconSection.default`, `IconRule.icon`, `Decoration.icon` et `Icon.file` ; un test nomme une référence vers `Icon` qui l'oublierait.
- Présentation de `Icon` : `"image": "file"`, avec l'icône générique par défaut.
- Les nœuds « Icône » de l'arbre et « Nouvelle icône » restent : ils servent à renommer et à supprimer.
- `app.model.json` : `Chooser` abstraite (`id`), `TreeChooser`, `ImageChooser`. Le chemin de `IconSection.image` et celui de `ImageChooser.file` se choisissent, donc suivent un renommage (D262).
- `ortelia:app` et le schéma restent comparés par `tests/app_schema.rs`.

## Risks / Trade-offs

- [Un programme laisse le fichier à moitié écrit quand Ortelia reprend le focus] → l'image est en erreur jusqu'au prochain retour du focus ; rien n'est perdu.
- [Une image importée puis abandonnée reste dans `icons/`] → elle se retrouve dans la grille ; Ortelia n'efface jamais une image.
- [Une icône noire est invisible sur le thème sombre] → la grille la montre comme l'arbre la montrera ; la couleur vient avec `bibliotheque-icones`.
- [La boîte de fichier demandée par la fenêtre de design ne lui est pas attachée : eframe ne donne que la poignée de la fenêtre principale] → elle s'ouvre sans parent, au premier plan ; la fenêtre de design n'accepte rien pendant ce temps.
- [« Ouvrir avec » de Windows n'est pas testable en automatique] → le lancement est isolé dans une fonction de quelques lignes ; vérifié au début de la tâche et au test manuel, avec un chemin qui contient des espaces et des accents.
- [Sous WSLg, le focus dépend du compositeur] → le comportement est testé sur l'intention ; un défaut de l'environnement n'empêche pas « Recharger la configuration ».
- [Le changement de forme des sélecteurs casse les copies au format 0.33] → pas de migration, comme pour les formats précédents ; l'annuaire ne déclare pas de sélecteur.
