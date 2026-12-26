# Proposition : un seul nœud pour les icônes, avec leur table

## Why

Dans l'arbre de la fenêtre de design, chaque icône déclarée est un nœud sous « Application » : une bibliothèque de quelques dizaines d'icônes repousse les présentations et la fenêtre loin de la vue, et rien ne montre les icônes ensemble. Les libellés avaient le même défaut, réglé par un nœud unique et une table (incrément 20). Ce changement est le quatrième et dernier de l'incrément des icônes (`docs/feuille-de-route-annuaire-design.md`).

## What Changes

- **Un seul nœud « Icônes »** sous « Application », sans enfant, à la place d'un nœud par icône. Il est toujours là, même sans icône.
- **Son formulaire est une table des icônes** : l'image, l'identifiant et le fichier, avec le bouton `…` de la boîte d'images. On y ajoute, supprime, trie et filtre les icônes.
- **Image de chaque ligne** : une table de contenu d'un formulaire peut montrer, devant chaque ligne, l'icône de son objet. L'option vaut pour toute application ; la table des icônes l'utilise, et l'image y suit le fichier dès qu'il est choisi, avant Appliquer.
- **Identifiant proposé** : choisir le fichier d'une icône qui n'a pas encore d'identifiant lui donne aussi celui du fichier, comme quand une icône est déclarée depuis un autre champ.
- **BREAKING** `app.json` au format 0.37, sans migration : `icons` est un objet obligatoire, qui tient la liste des icônes dans `items` ; une application sans icône déclare `"icons": {}`. Le widget `ContentTable` a une clé facultative de plus, `objectIcon`.

## Capabilities

### New Capabilities

- `icon-editor` : le nœud des icônes de la fenêtre de design, et leur table.

### Modified Capabilities

- `app-config` : format 0.37, `icons` en objet obligatoire, clé `objectIcon` de `ContentTable`, liste du sélecteur d'images de l'application de design.
- `config-schemas` : ces clés dans le schéma.
- `icons` : déclaration des icônes, exemples de l'image lue dans un attribut.
- `form-contents` : icône de l'objet devant une ligne d'un contenu en table.
- `image-chooser` : identifiant donné avec le fichier choisi.
- `configuration-editor` : arbre de la configuration, créations proposées, images des icônes.
- `new-application` : contenu de départ.
- `ui-snapshots` : capture de la table des icônes.

## Impact

- `ortelia-config`, `ortelia-model` : `IconsDef`, positions des erreurs (`icons.items[2].file`), `app.model.json` (classe `Icons`), schéma.
- `ortelia-presentation` : icône d'une ligne de contenu, identifiant donné par la boîte d'images.
- `ortelia-ui-egui` : colonne des images dans une table de contenu.
- `ortelia-service` : application de design, contenu de départ d'une application neuve.
- `examples/annuaire/app.json` et les applications d'essai des tests, au nouveau format.
- Aucune dépendance nouvelle.

## Fini quand

Dans une copie de l'annuaire en mode design, l'arbre a un seul nœud « Icônes » ; son formulaire montre les deux icônes avec leur image. On y ajoute une icône de la bibliothèque, on en renomme une autre, on applique, et la fenêtre principale est à jour ; après Enregistrer, l'application se rouvre à l'identique.

## Hors périmètre

- Une grille d'images à la place de la table : la boîte d'images la montre déjà.
- Ajouter plusieurs icônes de la bibliothèque en une fois.
- Supprimer du disque le fichier d'une icône retirée de la table.
- Dire dans la table où chaque icône est utilisée ; l'avertissement d'une icône inutilisée reste.
- Regrouper de même les sources, les canaux ou les actions.
