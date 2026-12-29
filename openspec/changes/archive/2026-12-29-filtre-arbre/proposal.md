# Filtre rapide d'un arbre

## Why

Dans un arbre de quelques centaines d'objets, trouver une station oblige à déplier et à parcourir les listes. La table a un filtre, l'arbre n'en a pas.

## What Changes

- Un arbre peut déclarer un filtre : un champ de texte dans son bandeau.
- Le filtre garde les objets dont le libellé contient tous les mots saisis, avec leurs ancêtres, qu'il déplie. Ce qu'un objet trouvé contient reste accessible en le dépliant.
- Effacer le filtre rend à l'arbre les nœuds dépliés qu'il avait, et garde visible la ligne courante choisie pendant le filtre.
- La configuration d'une vue propose une case pour le filtre, avec celles des boutons ; le groupe s'appelle « Bandeau ».
- **BREAKING** : `app.json` passe au format 0.49, sans migration.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `tree-view` : filtre, ses effets sur le dépliage et la sélection, mesure, champ dans le bandeau.
- `app-config` : clé `filter` du widget `Tree`, version du format.
- `config-schemas` : la clé dans le schéma.
- `view-configuration` : la case du filtre.

## Impact

`ortelia-config`, `app.model.json`, `ortelia-presentation` (arbre, configuration d'une vue, textes), `ortelia-ui-egui` (bandeau), fenêtre de design, schéma, exemple du réseau météo, documentation.
