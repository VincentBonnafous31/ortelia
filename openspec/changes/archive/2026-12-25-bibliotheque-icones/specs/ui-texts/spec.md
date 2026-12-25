## ADDED Requirements

### Requirement: Textes de la bibliothèque d'icônes
La boîte d'images d'un sélecteur qui a une bibliothèque SHALL avoir, dans la langue courante, les onglets `Mes images` (`My images`) et `Bibliothèque` (`Library`), la liste `Thème` (`Theme`) et son entrée `Tous les thèmes` (`All themes`), les réglages `Couleur` (`Color`) et `Fond` (`Background`), ce dernier de choix `Aucun` (`None`), `Carré` (`Square`) et `Disque` (`Disc`), le texte `Aucune icône ne correspond.` (`No icon matches.`) quand le filtre et le thème cachent toutes les cases, et la ligne `Icônes : Fluent UI System Icons (MIT), Material Design Icons (Apache 2.0) et Ortelia` (`Icons: Fluent UI System Icons (MIT), Material Design Icons (Apache 2.0) and Ortelia`). Les noms des icônes, de leurs thèmes et des couleurs SHALL être ceux de la langue courante.

#### Scenario: Bibliothèque en français
- **WHEN** l'on montre en français l'onglet « Bibliothèque »
- **THEN** la liste des thèmes a pour premières entrées `Tous les thèmes`, `Personnes` et `Lieux et bâtiments`

#### Scenario: Bibliothèque en anglais
- **WHEN** la langue courante est `en`, et que l'on montre le même onglet
- **THEN** la liste des thèmes a pour premières entrées `All themes`, `People` et `Places and buildings`, et la première case est `person`

## MODIFIED Requirements

### Requirement: Textes de la boîte d'images
La boîte d'images (voir `image-chooser`) SHALL avoir, dans la langue courante, les boutons `Importer un fichier…` (`Import a file…`), `Modifier…` (`Edit…`), `Choisir` (`Choose`) et `Annuler` (`Cancel`), le texte `Aucune image dans ce dossier.` (`No image in this folder.`) quand elle n'a aucune case, et le filtre de la demande de fichier `Images SVG` (`SVG images`). Les messages d'un import refusé et d'un lancement impossible SHALL citer le nom du fichier. Son titre est le libellé du champ.

#### Scenario: Boîte en français
- **WHEN** l'on ouvre la boîte d'images du champ `Icône par défaut` en français
- **THEN** elle a pour titre `Icône par défaut` et pour boutons `Importer un fichier…`, `Modifier…`, `Choisir` et `Annuler`

#### Scenario: Boîte en anglais
- **WHEN** la langue courante est `en`, et que l'on ouvre la même boîte
- **THEN** elle a pour titre `Default icon` et pour boutons `Import a file…`, `Edit…`, `Choose` et `Cancel`

#### Scenario: Dossier vide
- **WHEN** l'on ouvre en français la boîte d'images d'une application sans dossier `icons`, puis que l'on montre « Mes images »
- **THEN** la boîte montre `Aucune image dans ce dossier.`
