# Conception

## Context

Un nœud de l'arbre est un objet ou la liste d'un objet. L'arbre remonte d'un nœud à son parent par la contenance, pour déplier, suivre une sélection ou filtrer. Les boîtes de choix savent déjà dérouler un enfant `inline`, mais leurs lignes sont des chemins.

## Goals / Non-Goals

**Goals :** sauter un niveau de contenance, en gardant sélection, filtre, dépliage et suppression.

**Non-Goals :** références non contenantes, `class` et `when` dans un arbre de la fenêtre ; arbre d'un formulaire.

## Decisions

1. **La même option que les boîtes de choix.** `inline` a déjà ce sens, sa place dans le format et son champ dans la fenêtre de design. Un chemin à plusieurs maillons (`stations.equipements`) dirait la même chose d'une seconde façon.
2. **Un objet remplacé reste sur le chemin, sans ligne.** Le parent d'un nœud est le premier nœud montré au-dessus de lui. Les autres mécanismes en découlent.
3. **Une sélection reçue** qui porte un objet remplacé est ignorée, comme tout objet que l'arbre ne montre pas ; suivie, elle montre son plus proche ancêtre qui a une ligne.
4. **`group` et `inline` ensemble** : un nœud intermédiaire, et sous lui les enfants des objets de la référence.
5. **Création refusée à la vérification** dans une référence remplacée : l'objet créé disparaîtrait aussitôt. La configuration d'une vue ne la propose pas non plus.
6. **Création dans un objet remplacé** : son contenant ne se sélectionne pas, donc l'action ne s'applique jamais, sauf sous un nœud intermédiaire. La configuration d'une vue ne la propose pas ; la vérification l'accepte, comme toute action qu'aucune sélection ne permet encore.

## Risks / Trade-offs

- [Un objet remplacé et vide est invisible dans l'arbre] → c'est le but de l'option ; une table montre toujours ces objets.
- [Coût du parcours] → il reste paresseux ; mesuré sur 100 000 personnes.
