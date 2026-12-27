# Proposition : disposer la fenêtre par un clic droit

## Why

En mode design, la disposition de la fenêtre se construit objet par objet dans la fenêtre de design : créer un split, y créer des vues, nommer chacun. Une vue déjà en place ne peut pas être mise dans un split sans être refaite, et l'ordre des enfants d'un split ne se change pas. Le porteur du projet veut faire ces gestes là où il voit le résultat : dans la fenêtre de l'application.

Ce changement est le premier des quatre de l'incrément 22 (« Disposition à la souris », `docs/feuille-de-route-annuaire-design.md`) : `menu-disposition`, `nouvelle-vue`, `pile-onglets`, `deplacer-vues`.

## What Changes

- **Menu contextuel de disposition**, en mode design, par un clic droit n'importe où dans une vue de la fenêtre principale : les actions de l'application d'abord, puis un sous-menu par niveau, de la vue jusqu'à la fenêtre (`Vue : personnes`, `Split : principal`, `Split : general`, `Fenêtre`). Le niveau dont le sous-menu est ouvert est entouré.
- **Ajouter une vue** à droite, à gauche, au-dessus ou au-dessous d'une vue ou d'un split : sa place est coupée en deux par un nouveau split, et rien d'autre ne bouge. La vue ajoutée est vide.
- **Supprimer une vue**, après confirmation : ses voisines prennent sa place, et un split qui n'aurait plus qu'un enfant disparaît.
- **Split** : changer de direction, inverser l'ordre, égaliser les tailles.
- **Séparations** : en mode design, déplacer une séparation écrit les poids dans la configuration. Hors du mode design, cela reste un réglage de l'utilisateur.
- **Fenêtre** : « Garder cette taille » écrit la taille actuelle dans la configuration. Elle n'est jamais écrite sans cette demande.
- **Configurer…** montre l'objet dans la fenêtre de design.
- **Fenêtre sans contenu** : un bouton « Ajouter une vue » au centre, en mode design.
- **Vue vide** : en mode design, elle montre son identifiant.
- Le format de `app.json` ne change pas.

## Capabilities

### New Capabilities

- `layout-editor` : disposer la fenêtre de l'application en mode design, par le menu contextuel et par les séparations.

### Modified Capabilities

- `window-layout` : fin du déplacement d'une séparation, vue vide et fenêtre sans contenu en mode design.
- `change-tracking` : déplacement d'un objet dans une transaction, avec son identité.
- `actions` : le menu contextuel d'une table ou d'un arbre est suivi, en mode design, de celui de la disposition.
- `ui-snapshots` : capture du menu.

## Impact

- `ortelia-model` : opérations de déplacement de `Edit`, changement `Moved` du journal.
- `ortelia-service` : sources modifiées par un déplacement.
- `ortelia-presentation` : module `layout_editor`, entrées de menu propres à Ortelia, textes dans les deux catalogues.
- `ortelia-ui-egui` : menu d'une vue entière, contour d'un niveau, fin du geste d'une séparation, bouton du centre.
- Aucune dépendance nouvelle, aucun changement de format.

## Hors périmètre

- **Le contenu d'une vue ajoutée** (genre, données, fichier) et la sélection partagée : changement `nouvelle-vue`. D'ici là, le widget se choisit dans la fenêtre de design.
- **Les piles d'onglets** : changement `pile-onglets`, qui étend le format.
- **Déplacer une vue à la souris** : changement `deplacer-vues`.
- **Annuler un geste** : Ortelia n'a pas d'annulation. « Recharger la configuration » revient au dernier enregistrement, et perd les autres modifications de `app.json`.
- La disposition de la fenêtre de design elle-même.

## Fini quand

Sur une application sans contenu, en mode design : on refait à la souris la disposition de l'annuaire (une vue à gauche, deux autres à droite, aux parts 20/80 et 65/35), avec des vues vides. On inverse un split, on supprime une vue et on la remet. On enregistre, on ferme et on rouvre : la disposition est la même.
