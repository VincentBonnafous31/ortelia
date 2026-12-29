# Proposition : bandeau d'un arbre

## Why

Dans l'arbre du réseau météo, voir tous les capteurs demande un clic par station. Un arbre ne sait que déplier un nœud à la fois, et son seul bouton, « Suivre la sélection », ne se choisit que dans la fenêtre de design. C'est le premier sujet de l'étape « Travail sur l'arbre » de `docs/feuille-de-route.md`.

## What Changes

- **Tout déplier, tout replier** : deux boutons d'une vue arbre, chacun déclaré dans son widget. « Tout replier » remet l'arbre comme à l'ouverture, avec ses niveaux dépliés déclarés.
- **Un bandeau** au-dessus des lignes porte les boutons déclarés. Sans bouton déclaré, pas de bandeau.
- **Configuration d'une vue** : trois cases choisissent les boutons d'un arbre, dont « Suivre la sélection », grisée tant que l'arbre ne reçoit pas de sélection.
- `app.json` passe au format 0.48, sans migration.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `tree-view` : les deux gestes et le bandeau.
- `app-config` : `expandAll` et `collapseAll` du widget `Tree` ; version du format.
- `config-schemas` : ces deux clés.
- `view-configuration` : les cases des boutons.
- `ui-texts` : leurs noms.

## Impact

- `ortelia-config`, `app.model.json`, schéma : clés.
- `ortelia-presentation` : `TreeView`, configuration d'une vue, textes.
- `ortelia-ui-egui` : bandeau, deux icônes, cases.
- `ortelia-service` : application de design.

## Fini quand

Dans le réseau météo, on coche « Tout déplier » et « Tout replier » dans la configuration de l'arbre, et un clic montre ou cache tous les capteurs.

## Hors périmètre

- Le filtre de l'arbre et les enfants plus libres, qui sont les sujets suivants.
- Déplier une seule branche en entier.
- Les arbres des boîtes de choix et des champs de contenu.
- Des actions de l'application dans ce bandeau.
