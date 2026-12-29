# Conception

## Context

`TableView` garde les références de la racine à sa liste (`data`), et recalcule la liste à chaque révision du document. Le broker lui livre la sélection des autres vues ; elle en retient les objets de sa liste. Un arbre a déjà un bouton « Suivre la sélection ».

## Goals / Non-Goals

**Goals :** montrer la liste de l'objet sélectionné ; montrer la ligne reçue, au choix ; ne rien changer pour une table qui ne déclare rien.

**Non-Goals :** garder à l'écran la dernière liste quand la sélection change de nature ; plusieurs objets de départ à la fois ; un arbre dont les données partent de l'objet reçu.

## Decisions

1. **Une classe de départ, `from`, et le même chemin `data`.** Le chemin garde sa forme, sa vérification et sa boîte de choix ; seule la classe d'où il part change. Un chemin relatif dans `data` aurait demandé une seconde grammaire, et la classe manquerait à la vérification.
2. **La clé `from` et `followSelection` sont sur le widget**, et non dans la section table de la classe : elles parlent de ce que la vue reçoit, comme `receive`. Les options d'affichage (filtre, nombre d'éléments, en-têtes…) iront, elles, dans la section table.
3. **Un objet de départ par objet reçu, et il doit être le même pour tous.** Une seule règle couvre un capteur, une mesure, plusieurs mesures du même capteur, et rend vide un mélange.
4. **Vide plutôt que périmé.** Une station sélectionnée vide la table des mesures : garder les dernières ferait croire qu'elles sont celles de la station.
5. **La table redevient à préparer quand son objet de départ change** (`ortelia-presentation`) : ses index, faits de positions dans l'ancienne liste, sont vidés tout de suite, et recalculés à la prochaine préparation. Aucun événement n'en sort. Une sélection qui a perdu un objet supprimé part pendant la préparation elle-même : les vues sont alors préparées une seconde fois, sinon la table resterait vide à l'écran jusqu'au prochain geste.
6. **L'action de création demande sa liste à la table** au lieu de suivre un chemin depuis la racine : la règle est la même dans les deux cas.
7. **Une ligne changée sans être vue** : à la réception, si la vue est cachée par un onglet, elle demande un défilement jusqu'à sa ligne courante, comme après une flèche. L'interface ne dessine pas une vue cachée : elle le fait donc quand l'onglet est montré. La présentation sait seule ce qui est caché, et rien n'est à retenir entre l'événement et l'onglet.
8. **Une origine dont le chemin n'atteint rien est passée** (`ortelia-presentation`, sélecteurs) : le choix des données part de `from` si la table en a une, sinon de la racine de l'application. La règle vaut pour tout sélecteur, et ne change aucun de ceux qui existent : aucun n'a deux origines emboîtées.
9. **La configuration d'une vue propose les listes qu'aucun chemin depuis la racine n'atteint**, depuis la classe qui les déclare. Les autres combinaisons restent possibles dans la fenêtre de design.
10. **Une table juste ajoutée reçoit la sélection en cours.** Le broker ne garde aucun événement : après une reconstruction, la table sans objet de départ demande la sélection au premier widget de son canal qui en a une. Sans cela, il faudrait sélectionner un autre objet, puis revenir au premier.

11. **La hauteur minimale d'une vue se mesure à l'image dessinée** (`ortelia-ui-egui`, `layout/limits.rs`). egui_tiles n'a qu'une taille minimale, la même en largeur et en hauteur : assez grande pour deux lignes sous un bandeau, une barre d'outils et des onglets, elle empêcherait de réduire un arbre en largeur. Chaque vue à lignes donne donc le bas de sa deuxième ligne, et les parts d'egui_tiles sont corrigées après un déplacement. Seul un déplacement est limité : une petite fenêtre garde ses parts, sinon elles seraient perdues quand on l'agrandit de nouveau.

## Risks / Trade-offs

- [Un capteur de 100 000 mesures se trie à chaque sélection] → même coût qu'à l'ouverture d'une table, sous les 200 ms demandées ; mesuré à l'étape des gros volumes, avec le cas d'une table cachée par un onglet, dont les lignes sont calculées aussi.
- [Une classe qui se contient : l'enfant sélectionné dans la table devient départ dans une autre] → voulu : la table qui envoie ne reçoit pas son propre événement, et reste en place.
