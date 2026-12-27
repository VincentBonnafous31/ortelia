# Proposition : des vues empilées en onglets

## Why

La fenêtre d'une application ne sait que partager son espace : chaque vue ajoutée réduit les autres. Des vues que l'on ne regarde pas ensemble (deux tables, un formulaire et une aide) doivent pouvoir occuper la même place, une à la fois, choisies par leur titre.

Ce changement est le troisième des quatre de l'incrément 22 (« Disposition à la souris », `docs/feuille-de-route-annuaire-design.md`), après `menu-disposition` et `nouvelle-vue`. Le critère « Fini quand » de l'incrément est déjà atteint ; celui-ci complète ce que la souris sait disposer, et prépare `deplacer-vues`.

## What Changes

- **BREAKING** : `app.json` passe au format 0.41. Nouveau conteneur `TabStack` (« pile d'onglets ») : un identifiant et au moins deux enfants, chacun une vue, un split ou une pile. Il se met partout où une vue se met.
- **Titre d'un onglet** : clé facultative `title` d'une vue, d'un split ou d'une pile, une clé de libellé. Sans elle, l'onglet porte l'identifiant de sa vue.
- **Dans l'application** : un titre par onglet au-dessus de la pile ; un clic montre l'onglet. Les vues cachées restent vivantes : elles suivent la sélection et gardent leur état. Un onglet dont un formulaire a des modifications non appliquées a un titre précédé de `* `.
- **Onglet courant** gardé dans l'état de session.
- **En mode design**, dans le menu du clic droit :
  - « Ajouter une vue », « dans un onglet » ;
  - un split se met en onglets, une pile se met côte à côte ou l'un sous l'autre ;
  - l'onglet courant se déplace à gauche ou à droite.
- **Dans la fenêtre de design** : les piles d'onglets ont leur nœud, leur icône et leurs actions de création ; le titre d'un onglet se choisit, ou se crée par le bouton `+`.

## Capabilities

### New Capabilities

- `tab-stacks` : les vues empilées en onglets de la fenêtre d'une application : titres, onglet courant, vues cachées.

### Modified Capabilities

- `app-config` : format 0.41, conteneur `TabStack`, titre d'un contenu.
- `window-layout` : l'arbre de disposition a des piles ; la règle « pas d'onglets » ne vaut plus que sans pile.
- `layout-editor` : ajouter dans un onglet, changer un split en pile et inversement, déplacer un onglet, supprimer dans une pile.
- `session-state` : onglet courant de chaque pile.
- `configuration-preview` : onglet courant gardé quand la configuration change.
- `configuration-editor` : piles et titres dans la fenêtre de design.
- `ui-snapshots` : capture d'une pile d'onglets.

## Impact

- `ortelia-config` : type `TabStackDef`, clé `title`, vérification ; `schemas/app.schema.json` régénéré.
- `ortelia-model` : `app.model.json` décrit le nouveau conteneur.
- `ortelia-service` : application de design (libellés, icône, actions, formulaire d'une vue).
- `ortelia-presentation` : nœud `TabStackNode` de la disposition, intention `ShowTab`, session, gestes du module `layout_editor`, textes dans les deux catalogues.
- `ortelia-ui-egui` : conteneur `Tabs` d'egui_tiles, déjà une dépendance.
- Les fichiers `app.json` du dépôt passent au format 0.41 ; ceux des utilisateurs doivent changer leur `formatVersion`.

## Hors périmètre

- **Déplacer une vue ou un onglet à la souris** : changement `deplacer-vues`.
- **Fermer un onglet** hors du mode design, ou en cacher un selon les données.
- **Icône d'un onglet**, et titre tiré de l'objet montré.
- **Raccourcis clavier** pour passer d'un onglet à l'autre : Tab et Espace suffisent pour l'instant.
- **Titre d'un onglet dans la configuration à sa place** : il se règle dans la fenêtre de design, que « Tout configurer… » ouvre sur la vue.
