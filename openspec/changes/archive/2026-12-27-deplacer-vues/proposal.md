# Proposition : déplacer les vues à la souris

## Why

En mode design, le menu de la disposition ajoute, supprime et retourne des vues, mais n'en déplace aucune : pour mettre le formulaire sous la table au lieu de sa droite, ou à côté de l'arbre, il faut passer par l'arbre de la fenêtre de design. Le geste attendu est de prendre la vue et de la poser ailleurs.

Ce changement est le dernier des quatre de l'incrément 22 (« Disposition à la souris », `docs/feuille-de-route-annuaire-design.md`), après `menu-disposition`, `nouvelle-vue` et `pile-onglets`. Le critère « Fini quand » de l'incrément (la fenêtre de l'annuaire se refait à la souris) est déjà atteint ; celui-ci termine l'incrément.

## What Changes

- **En mode design**, une vue se prend par son bandeau, et un onglet par son titre (un split rangé en onglet compris). On la dépose :
  - près d'un bord d'une autre vue : à côté d'elle, de ce côté ;
  - au milieu d'une autre vue : dans un onglet avec elle ;
  - sur le titre d'un onglet : dans sa pile, avant ou après lui ;
  - contre un bord de la fenêtre : le long de ce bord, sur toute sa longueur.
- **Pendant le geste**, la place où la vue ira est teintée. Une place qui ne changerait rien, ou impossible, ne l'est pas. Échap abandonne.
- **La vue garde tout** : contenu, sélection, réglages en cours, titre d'onglet. Un split ou une pile à qui il ne reste qu'un enfant disparaît, comme à la suppression d'une vue.
- Le geste est une transaction sur la configuration éditée, comme ceux du menu.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `layout-editor` : prendre et déposer un contenu, places, marque.
- `window-layout` : en mode design, une vue se déplace.
- `ui-snapshots` : capture d'une vue tenue au-dessus d'une autre.

## Impact

- `ortelia-presentation` : module `view_moves` (places d'un contenu, marque), geste `MoveContent` du module `layout_editor`.
- `ortelia-ui-egui` : bandeau et titres d'onglet saisissables, marque dessinée par le module `layout`.
- Formats de fichiers inchangés. Aucun nouveau texte.

## Hors périmètre

- **Hors du mode design** : la disposition d'une application ne change pas à la souris.
- **Échanger deux vues** par un geste, ou en copier une.
- **Ouvrir un onglet caché en le survolant** pendant le geste : on montre d'abord l'onglet voulu.
- **Prendre un split entier** qui n'est pas dans un onglet : il n'a pas de bandeau.
- **Au clavier** : les gestes du menu de la disposition et l'arbre de la fenêtre de design.
