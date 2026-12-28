# Proposition : choisir le fichier d'un champ

## Why

Dans la fenêtre de design, le fichier d'une source se tape à la main : il faut connaître son chemin exact, et une faute ne se voit qu'après Appliquer. C'est une remarque de l'essai de l'import d'un JSON Schema : un schéma ne contient pas de données, il faut donc ajouter leur source juste après. Ce changement appartient à l'étape en cours de `docs/feuille-de-route.md`, le réseau de stations météo.

## What Changes

- **Sélecteur de fichier** : `app.json` peut déclarer un troisième genre de sélecteur, `FileChooser`, à côté de `TreeChooser` et d'`ImageChooser`. Un champ de type texte qui le cite a un bouton `…` qui ouvre la boîte de fichier du système. Une extension facultative filtre les fichiers.
- **Chemin écrit** : relatif au dossier du fichier de la source qui tient l'objet si le fichier choisi est dans ce dossier, absolu sinon. C'est la règle déjà suivie par la configuration d'une vue.
- **Fenêtre de design** : le champ `Fichier` d'une source a ce bouton. La saisie au clavier reste possible, par exemple pour un fichier qui n'existe pas encore.
- **BREAKING** `app.json` au format 0.46, sans migration : `FileChooser` s'ajoute aux sélecteurs.

Rien n'est propre aux sources dans le code : une application peut choisir de même la notice d'un appareil ou la photo d'une station.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `app-config` : format 0.46, sélecteur de fichier déclaré et vérifié.
- `config-schemas` : `FileChooser` dans le schéma.
- `file-chooser` : demande du fichier d'un champ, filtre facultatif.
- `form-view` : bouton de choix d'un sélecteur de fichier.
- `object-chooser` : boîte en arbre réservée au `TreeChooser`, les autres genres étant deux.
- `configuration-editor` : fichier d'une source choisi.
- `ui-texts` : nom du filtre d'après l'extension.

## Impact

- `ortelia-config` : type `FileChooserDef`, vérification, messages d'erreur dans les deux langues, schéma.
- `ortelia-model` : classe `FileChooser` dans `app.model.json`.
- `ortelia-service` : application de design (sélecteur `fichier-json`, descripteur de `File`, formulaire, libellés et entrée de création du nouveau genre).
- `ortelia-presentation` : demande de fichier d'un champ et sa réponse.
- `ortelia-ui-egui` : demande sans filtre. Aucune dépendance nouvelle.

## Fini quand

Après l'import d'un JSON Schema, on ajoute la source d'un fichier conforme sans taper son chemin, et ses données se montrent.

## Hors périmètre

- **Le champ `Fichier` du modèle** : la fenêtre de design n'édite que le modèle ouvert. Ce champ refuse un autre fichier, et, tant que le modèle n'est pas créé, un fichier qui existe déjà. Or la boîte du système ne fait choisir que des fichiers qui existent : le bouton ne mènerait qu'à une erreur.
- Choisir un modèle à importer (champ `Modèle` d'un import) : le mécanisme le permettra, par une ligne dans l'application de design.
- Choisir un dossier, plusieurs fichiers, ou le nom d'un fichier à créer.
- Plusieurs extensions pour un même sélecteur.
- Copier le fichier choisi dans le dossier de l'application.
