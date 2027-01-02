# Conception

## Context

- Un geste de disposition est une transaction sur la configuration éditée (`EditedWindow`, module `layout_editor` d'`ortelia-presentation`) ; l'application la suit par l'aperçu. Il nomme les contenus par leur identifiant, unique dans toutes les fenêtres.
- `WindowLayout` tient déjà les arbres de toutes les fenêtres, et l'aperçu rend son état à une vue d'après son seul identifiant : une vue qui change de fenêtre garde donc sélection, tri, filtre et nœuds dépliés.
- Une quinzaine d'endroits lisent encore `layout.root` ou `window` seuls.
- L'interface dessine chaque fenêtre par les mêmes `LayoutTiles`. Le contenu tenu est gardé par egui (`DragAndDrop`), commun à toutes ses fenêtres ; la souris, elle, est propre à chacune.
- egui, eframe et egui-wgpu 0.37, winit 0.30.13. Context7 ne donne que des exemples de ces versions : les comportements cités ici sont lus dans leurs sources.

## Goals / Non-Goals

**Goals :** un seul code pour toutes les fenêtres, sans cas « principale » et « secondaire » là où il n'y a pas de différence ; rien de plus à calculer hors d'un geste.

**Non-Goals :** connaître l'ordre des fenêtres à l'écran, qu'aucune de ces bibliothèques ne donne.

## Decisions

1. **Un geste trouve sa fenêtre par le contenu qu'il nomme.** Seuls les gestes sur une fenêtre la citent : première vue, taille à garder, « Configurer… ». Elle est désignée comme ailleurs dans la présentation : `Option<String>`, `None` pour la principale. Un type à part serait plus explicite, mais `dialog_window`, `waits` et `dispatch_from` suivent déjà cette convention.
2. **`EditedWindow` devient l'ensemble des fenêtres éditées** (`EditedWindows`). `Window` et `SecondaryWindow` sont deux classes sans parente commune : leurs références `content` et leurs attributs de taille sont distincts, et se demandent par la fenêtre. Leur donner une superclasse changerait le modèle `ortelia:app` pour trois attributs, sans rien simplifier d'autre.
3. **« Déplacer vers » est un déplacement à la souris contre le bord droit** de la fenêtre choisie : même calcul (`view_moves`), même intention `MoveContent`. Une fenêtre vide et une nouvelle fenêtre sont deux places de plus (`ContentPlace::Window` et `NewWindow`) ; la seconde crée la fenêtre dans la même transaction.
4. **Une fenêtre nouvelle s'ouvre parce que l'aperçu la découvre**, et non parce qu'un geste l'a créée : le menu et la fenêtre de design passent par le même chemin. La disposition précédente donne les fenêtres connues ; une fenêtre au même rang qu'une disparue, dans une liste de même longueur, est la même, renommée. L'ouverture ne s'applique pas à une application réparée, dont la disposition précédente est vide, ni au retour au fichier quand on quitte le mode design : personne n'y a ajouté de fenêtre.
5. **Le glissement se décide une fois toutes les fenêtres dessinées** (`ortelia-ui-egui`, module `content_drag`). Pendant son dessin, chaque fenêtre note sa place à l'écran ; celle du contenu tenu note la souris, qu'elle continue de recevoir hors de ses bords. Ensuite, un seul endroit trouve la fenêtre visée, convertit la souris dans son repère et demande la place à la présentation ; la marque est dessinée à l'image suivante. Décider dans chaque fenêtre demanderait de garder le relâchement d'une image à l'autre : la fenêtre visée peut être dessinée avant celle qui le voit.
6. **La place d'une fenêtre se compte en pixels de l'écran** : deux écrans peuvent avoir des échelles différentes, et egui donne la place d'une fenêtre dans l'échelle de la sienne.
7. **La fenêtre visée est celle du contenu tenu si la souris est dedans**, sinon la dernière à avoir eu le focus. Prendre une vue donne le focus à sa fenêtre, donc elle est devant ; pour les autres, l'ordre du focus est la meilleure approximation de l'ordre à l'écran. La fenêtre de design compte dans cet ordre, sans donner de place. Une fenêtre cache par toute son étendue (`outer_rect`), barre de titre comprise, mais ne donne de place qu'en dedans (`inner_rect`) : relâcher sur une barre de titre ne dépose pas la vue dans la fenêtre de derrière.
8. **Seule la fenêtre du contenu tenu peut l'oublier.** Aujourd'hui, toute fenêtre dont la souris n'a pas de bouton enfoncé efface ce qui est tenu, pour un relâchement perdu : elle effacerait ce qu'une autre tient. Cela vaut aussi pour la fenêtre de design, dont des vues peuvent avoir l'identifiant de celle qui est tenue (`arbre`, `proprietes`).
9. **Dans les tests sans écran**, les fenêtres secondaires sont dessinées dans la principale et partagent sa souris : une même fonction choisit la fenêtre, les secondaires étant devant. La conversion d'un repère à l'autre est une fonction pure, testée à part.

## Essai du glissement entre fenêtres

Joué le 2 janvier 2027, hors du dépôt : deux fenêtres d'egui de 400 × 300 points, l'une dessinée dans l'image de l'autre, et une souris simulée qui va de l'une à l'autre, dans les deux sens.

| | Souris hors de la fenêtre | Relâchement | Point retrouvé |
|---|---|---|---|
| Windows 11 | reçue par la fenêtre du bouton enfoncé, en coordonnées négatives ou au-delà de sa taille | reçu par elle, avec la position | exact, au pixel |
| X11 (Xvfb) | de même | de même, mais la position courante est déjà oubliée : lire celle du geste (`interact_pos`), comme aujourd'hui | exact, au pixel |

Les deux fenêtres étaient à la même échelle. Sous Wayland, `inner_rect` n'est jamais donné.

## Essai du code final

Joué le 2 janvier 2027 dans Ortelia, en mode design, sur une copie de l'annuaire avec une seconde fenêtre : une souris simulée, sous Windows 11 et sous X11 (Xvfb, sans gestionnaire de fenêtres).

| Geste | Windows | X11 |
|---|---|---|
| Une vue de la principale au milieu de la seconde | un onglet | un onglet |
| Une vue contre le bord gauche de la seconde | à gauche de tout son contenu | de même |
| La même, rendue à la principale restée vide | elle la remplit | de même |
| Relâcher sur la barre de titre de la seconde | rien ne change | pas de barre de titre |

La place se teinte dans la fenêtre visée, et la vue tenue pâlit dans la sienne. Reste à voir à la main : deux écrans d'échelles différentes, et des fenêtres qui se recouvrent.

## Risks / Trade-offs

- [Une fenêtre recouvre celle que l'on vise, et l'ordre du focus se trompe] → la marque montre la place avant de relâcher ; « Déplacer vers » marche toujours.
- [La marque a une image de retard] → elle n'est visible à aucune cadence usuelle, et le dépôt utilise la position de l'image où le bouton est relâché.
- [La position de défilement d'une vue déplacée est perdue, car egui la garde par fenêtre] → accepté : la ligne courante reste sélectionnée.
- [Une fenêtre non renommée mais remplacée au même rang passe pour renommée] → elle garde l'état de l'ancienne, ouverte ou fermée ; le sous-menu « Fenêtres » l'ouvre.
