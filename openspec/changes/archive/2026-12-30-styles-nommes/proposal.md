# Styles nommés

## Why

Une table montre l'état d'un objet par une icône, mais une icône se cherche ligne par ligne. Une station hors service en gris barré, une alerte rouge en gras sur fond rouge pâle se voient d'un coup d'œil. Rien ne permet aujourd'hui de le demander. Thème « Table » de la feuille de route, sujet « Styles », première partie.

## What Changes

- `app.json` déclare des styles nommés, dans l'objet obligatoire `styles` : couleur du texte, couleur du fond, gras, italique, souligné, barré, chasse fixe. Les couleurs s'écrivent comme en CSS (`#rrggbb`), le reste par oui ou non.
- La présentation d'une classe peut avoir une section `style` : un style par défaut et des règles, une condition et un style chacune, comme les icônes. Elle donne le style des **lignes** de cette classe, dans toutes les tables, de vue ou de formulaire. La première règle vraie gagne.
- Une **colonne** de la section table peut avoir une même section `style`, pour ses cellules. Elle complète le style de la ligne, et l'emporte quand les deux disent quelque chose.
- Sans couleur de texte, un fond coloré a un texte noir ou blanc, le plus lisible. Une ligne sélectionnée garde les couleurs de la sélection.
- Une police grasse est ajoutée au programme : celle d'egui n'en a pas.
- En mode design, un nœud « Styles » montre les styles en table, et la présentation d'une classe a une case « Style ».
- **BREAKING** : le format d'`app.json` devient 0.57, sans migration ; ajouter `"styles": {}` et changer `formatVersion` suffit.

Fini quand : dans l'exemple `reseau-meteo`, les stations hors service sont grises et barrées, le niveau d'une alerte est coloré, et ces styles se déclarent en mode design, sans écrire de JSON.

Hors périmètre : choisir une couleur dans une palette (changement suivant, `champ-couleur`) ; la hauteur des lignes et le fond alterné (`aspect-lignes`) ; la taille des lettres, puisque les lignes ont une hauteur fixe ; le style des nœuds d'un arbre et des champs d'un formulaire hors d'une table ; une couleur par thème, clair ou sombre ; des fichiers CSS ; le style réglé par l'utilisateur.

## Capabilities

### New Capabilities

- `styles` : styles d'une application, section `style` d'une présentation et d'une colonne, style d'une cellule, dessin.

### Modified Capabilities

- `app-config` : clé `styles`, clé `style` d'une colonne, version du format.
- `class-presentations` : section `style` héritée comme les autres.
- `config-schemas` : styles dans le schéma et dans le modèle de la configuration.
- `configuration-editor` : nœud « Styles » et sa table.
- `presentation-editor` : case et section « Style ».
- `new-application` : `styles` vide au départ.
- `ui-snapshots` : capture d'une table à styles.

## Impact

`ortelia-model` (modèle `ortelia:app`), `ortelia-config` (styles, couleur, vérification, schéma), `ortelia-service` (application de design, bibliothèque d'icônes, qui partage le type d'une couleur), `ortelia-presentation` (tables de vue et de formulaire), `ortelia-ui-egui` (police, dessin des cellules), exemples, données de test, programme de mesure, guide. L'exécutable grossit d'environ 0,35 Mo : la police Ubuntu Bold, sous licence UFL, de la même famille que celle d'egui.
