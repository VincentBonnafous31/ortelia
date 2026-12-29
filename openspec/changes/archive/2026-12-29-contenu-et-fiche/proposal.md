# Proposition : contenu et fiche

## Why

Pour montrer les interventions d'une station, il faut aujourd'hui choisir des colonnes dans le widget, alors que la section table d'`Intervention` les décrit déjà. Et la table montre une fiche dès que l'on sélectionne une ligne, sans l'avoir demandé ni pouvoir la placer. Ce sont deux remarques de l'essai du pas à pas du réseau météo, l'application du thème en cours de `docs/feuille-de-route.md`.

## What Changes

- **Colonnes** : une table du contenu a les colonnes de la section table de la classe de ses lignes, comme une vue table. **BREAKING** : la clé `columns` du widget disparaît.
- **Table ou arbre seul** : `ContentTable` et `ContentTree` ne montrent plus rien d'autre que la liste. **BREAKING**
- **Contenu et fiche** : un nouveau widget, `ContentWithForm`, contient une table ou un arbre (`viewer`) et place la fiche de l'objet sélectionné dessous ou à droite (`side`). Il marche aussi dans une autre fiche.
- **Fenêtre de design** : elle propose ce widget, et s'en sert pour ses propres formulaires.
- `app.json` reste au format 0.47, livré avec ce changement.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `form-contents` : colonnes, tri initial, table seule, contenu et fiche.
- `content-tree` : arbre seul, ou avec fiche.
- `app-config`, `config-schemas` : nouveau widget, clé retirée.
- `presentation-editor`, `configuration-editor` : réglages du widget.

## Impact

- `ortelia-config`, `app.model.json`, schéma ; application de design de `ortelia-service`.
- `ortelia-presentation` : tables et fiches d'un formulaire. `ortelia-ui-egui` : place de la fiche.
- Les exemples et `test-data/` qui utilisent ces widgets.

## Fini quand

Dans le réseau météo, le formulaire d'une station montre ses interventions avec les colonnes de la vue Interventions, et la fiche de l'intervention à droite, sans avoir décrit deux fois les colonnes.

## Hors périmètre

- Déplacer à la souris la séparation entre la liste et la fiche.
- L'alignement, l'icône et la valeur masquée d'une colonne dans une table du contenu : ses cellules se modifient.
- Une fiche qui répète les propriétés déjà en colonnes.
