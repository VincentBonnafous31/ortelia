# Proposition : nœuds intermédiaires d'un arbre

## Why

Sous le nœud du réseau météo, l'arbre montre les stations et les zones d'alerte à la suite, sans rien pour les séparer. Avec quelques dizaines de stations, on ne voit plus les zones. C'est une remarque de l'essai du pas à pas du réseau météo, et un besoin déjà noté dans le thème « Arbre » de `docs/feuille-de-route.md`.

## What Changes

- **Nœud intermédiaire** : un enfant d'arbre peut avoir `group`. Ses objets passent alors sous un nœud qui porte le libellé de la référence (« Stations », « Zones d'alerte »), avec une icône facultative.
- **Sélection** : ce nœud n'est pas un objet ; le sélectionner vide la sélection. Son menu contextuel ne propose que l'ajout à sa liste.
- **Fenêtre de design** : une case « Nœud intermédiaire » sur la ligne d'un enfant d'arbre, et l'icône quand elle est cochée.
- `app.json` reste au format 0.47, livré avec ce changement.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `tree-view` : nœuds intermédiaires, leur sélection, leurs actions et leur marque.
- `app-config` : `group` et `icon` d'un enfant d'arbre.
- `config-schemas` : ces deux clés.
- `presentation-editor` : case et icône.

## Impact

- `ortelia-config`, `app.model.json` : clés, vérification, schéma.
- `ortelia-presentation` : `TreeView`, actions, marques de validation, aperçu.
- `ortelia-service` : application de design. Rien dans `ortelia-ui-egui` : la ligne se dessine comme les autres.

## Fini quand

Dans le réseau météo, on coche deux cases, et l'arbre a les nœuds « Stations » et « Zones d'alerte ».

## Hors périmètre

- Regrouper par la valeur d'un attribut (stations par département), ou sous un texte libre.
- Le nombre d'objets dans le libellé.
- Les arbres des boîtes de choix et des champs de contenu.
