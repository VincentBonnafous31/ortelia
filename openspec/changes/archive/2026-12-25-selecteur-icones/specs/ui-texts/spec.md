# Spec Delta

## ADDED Requirements

### Requirement: Textes de la boîte d'images
La boîte d'images (voir `image-chooser`) SHALL avoir, dans la langue courante, les boutons `Importer un fichier…` (`Import a file…`), `Modifier…` (`Edit…`), `Choisir` (`Choose`) et `Annuler` (`Cancel`), le texte `Aucune image dans ce dossier.` (`No image in this folder.`) quand elle n'a aucune case, et le filtre de la demande de fichier `Images SVG` (`SVG images`). Les messages d'un import refusé et d'un lancement impossible SHALL citer le nom du fichier. Son titre est le libellé du champ.

#### Scenario: Boîte en français
- **WHEN** l'on ouvre la boîte d'images du champ `Icône par défaut` en français
- **THEN** elle a pour titre `Icône par défaut` et pour boutons `Importer un fichier…`, `Modifier…`, `Choisir` et `Annuler`

#### Scenario: Boîte en anglais
- **WHEN** la langue courante est `en`, et que l'on ouvre la même boîte
- **THEN** elle a pour titre `Default icon` et pour boutons `Import a file…`, `Edit…`, `Choose` et `Cancel`

#### Scenario: Dossier vide
- **WHEN** l'on ouvre en français la boîte d'images d'une application sans dossier `icons`
- **THEN** la boîte montre `Aucune image dans ce dossier.`
