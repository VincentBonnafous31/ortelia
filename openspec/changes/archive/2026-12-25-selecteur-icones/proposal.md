# Proposition : choisir une icône en voyant les images

## Why

Pour donner une icône à une classe, il faut aujourd'hui copier un SVG à la main dans le dossier de l'application, créer un nœud « Icône », taper son identifiant et son fichier, puis la retrouver par son nom dans une liste où toutes les icônes ont la même image. Ce changement est le premier des trois de l'incrément des icônes (`docs/feuille-de-route-annuaire-design.md`) : l'icône se choisit dans une grille qui montre les images.

## What Changes

- **Boîte d'images** : le bouton `…` d'un champ qui choisit une icône (icône par défaut, règle, décoration) ouvre une grille des images du dossier `icons/` de l'application, avec leur nom et un filtre. Choisir une image que la configuration ne déclare pas encore l'y déclare. Le fichier d'une icône se choisit dans la même grille.
- **Importer un fichier…** : copie tout de suite un SVG dans `icons/`, après l'avoir vérifié, sans jamais remplacer un fichier.
- **Modifier…** : ouvre l'image choisie dans un programme de l'ordinateur. Au retour dans Ortelia, l'image est relue et montrée partout, fenêtre principale comprise.
- **Vraies images** : dans l'arbre, les listes et le bandeau de la fenêtre de design, une icône est montrée par sa propre image. Une section `icon` peut lire l'image d'un objet dans un de ses attributs (`image`).
- **BREAKING** `app.json` au format 0.34, sans migration : les sélecteurs sont polymorphes (`TreeChooser`, celui d'aujourd'hui, et `ImageChooser`), et la section `icon` a une clé facultative `image`. Rien n'est propre aux icônes dans le code : un annuaire peut choisir et montrer de même une image par personne.

## Capabilities

### New Capabilities

- `image-chooser` : boîte qui choisit une image d'un dossier pour un champ, déclare l'objet qui la désigne, importe un fichier et l'ouvre dans un autre programme.

### Modified Capabilities

- `app-config` : format 0.34, genres de sélecteur, sélecteur d'images vérifié, clé `image` d'une section `icon`.
- `icons` : image d'un objet lue dans un attribut, fichiers relus quand ils changent.
- `configuration-editor` : icônes choisies par leur image, fichiers relus au retour dans la fenêtre, chemins des nouvelles clés choisis.
- `configuration-preview` : image modifiée suivie.
- `config-schemas` : genres de sélecteur et clé `image` dans le schéma.
- `form-view` : bouton de choix d'un sélecteur d'images.
- `object-chooser` : boîte en arbre réservée au sélecteur `TreeChooser`.
- `file-chooser` : demande d'un fichier d'image.
- `ui-texts` : textes de la boîte d'images.
- `ui-snapshots` : capture de la boîte d'images.

## Impact

- `ortelia-config` : types de `app.json`, vérification, messages d'erreur dans les deux langues.
- `ortelia-model` : `app.model.json` (classe `Chooser` abstraite, `TreeChooser`, `ImageChooser`, attribut `IconSection.image`).
- `ortelia-service` : lecture d'un dossier d'images, import, date des fichiers ; application de design (un sélecteur, les descripteurs qui le citent, l'image d'une icône).
- `ortelia-presentation` : boîte d'images, cache des images, icône d'un objet, demandes de fichier et d'ouverture dans un programme.
- `ortelia-ui-egui` : dessin de la grille, images lues dans un fichier, retour du focus, lancement du programme. La crate `open` 5.4.5, déjà dans `Cargo.lock` par egui_kittest, devient une dépendance directe sous Linux.

## Fini quand

Critère de la feuille de route : les icônes de l'annuaire se refont sans JSON, en partant de fichiers SVG quelconques.

## Hors périmètre

- La bibliothèque d'icônes par thème, la couleur et le fond : changement `bibliotheque-icones`. La boîte de celui-ci n'a pas d'onglet.
- Les icônes selon des conditions dans les colonnes d'une table : changement `icones-table`.
- Un éditeur SVG dans Ortelia et la génération d'images.
- Les images autres que SVG et les sous-dossiers.
- Supprimer ou renommer un fichier du dossier : Ortelia n'efface jamais une image.
- L'action de synchronisation ou d'import par une commande générique (`Command`) : elle attendra les plugins.
