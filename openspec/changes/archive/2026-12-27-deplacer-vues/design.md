# Conception : déplacer les vues à la souris

## Context

Le module `layout_editor` de `ortelia-presentation` change la fenêtre de la configuration éditée par des gestes (`ArrangeIntent`), chacun une transaction ; la fenêtre principale suit par l'aperçu. Le Document sait déplacer un objet (`Edit::move_to`), l'envelopper (`Edit::enclose`) et remplacer un conteneur par son enfant (`Edit::replace_by_child`). Depuis `glisser-deposer`, les nœuds d'un contenu en arbre se rangent à la souris : la présentation donne la place et l'intention, l'interface tient le geste par `DragAndDrop` d'egui.

egui 0.37 et egui_tiles 0.18, vérifiés dans leurs sources (egui_tiles n'est pas dans Context7).

## Goals / Non-Goals

**Goals** : tout déplacement de vue par un seul geste, sans boîte ; aucune structure inutile laissée derrière (split d'un enfant, splits imbriqués de même direction) ; la logique testée sans interface.

**Non-Goals** : l'échange de deux vues, l'ouverture d'un onglet au survol, un geste hors du mode design.

## Decisions

- **D410. Pas le glisser-déposer d'egui_tiles.** Il change son propre arbre, avec ses règles de simplification et ses places ; la disposition est celle de la configuration, et le geste une transaction sur elle. egui_tiles ne fait que placer les tuiles, dont l'interface relit les rectangles. *Écarté* : le laisser faire, puis traduire l'arbre obtenu, ce qui perdrait les identifiants des splits.
- **D411. La place est donnée par la présentation** (module `view_moves`, `AppState::drop_content`) : l'interface dit ce qui est tenu, où est le pointeur, le rectangle de ce qu'il survole (`Area`, quatre nombres, sans egui) et celui de la fenêtre ; la réponse est l'aire à teinter et l'intention. Comme `ContentTree::drop_place` (D359).
- **D412. L'intention nomme une place de la disposition** : `MoveContent { content, to }`, où `to` (`ContentPlace`) est « dans tel conteneur, à tel rang, compté sans le contenu » (`Into`) ou « avec tel contenu, dans un nouveau split ou une nouvelle pile » (`Around`). La présentation choisit entre les deux ; l'exécution ne redécide rien. Une place qui ne change rien n'est pas une place : `None`.
- **D413. S'insérer plutôt qu'imbriquer.** À côté d'un enfant d'un split de même direction, le contenu entre dans ce split, au contraire d'« Ajouter une vue », qui coupe toujours la place en deux : un déplacement sert souvent à changer l'ordre, et des splits imbriqués s'accumuleraient à chaque geste. Pour la même raison, si le contenu quitte un split de deux enfants pour se remettre avec l'autre, la place est cherchée autour de ce split, qui va disparaître ; et un split qui prend la place d'un conteneur disparu, dans un split de sa direction, lui donne ses enfants. Un split déplacé, lui, reste entier.
- **D414. À côté d'un onglet veut dire à côté de sa pile**, car c'est ce que l'on voit : la vue montrée occupe la place de la pile. C'est aussi ce qui sort un onglet de sa pile, déposé près de son propre bord. Partager la place d'un onglet reste au menu.
- **D415. Part moyenne** pour un contenu inséré dans un split. *Écarté* : la moitié de son voisin, qui donnerait un dixième de la fenêtre à une vue posée à côté de l'arbre. Les parts viennent de ce que la fenêtre montre, réglages de l'utilisateur compris, et sont écrites comme une séparation relâchée (D379), dans la transaction du déplacement : celles de chaque split dont les enfants changent, avant le geste telles que montrées, après lui en pourcentages entiers.
- **D416. Le contenu bouge d'abord, le conteneur quitté disparaît ensuite**, dans la même transaction. L'objet déplacé reste le même : sélection de la fenêtre de design et réglages en cours d'une vue, rangés par objet (D388), le suivent. Le conteneur réduit à un enfant suit la règle de la suppression d'une vue (D407). Un titre d'onglet suit son contenu.
- **D417. Le geste d'egui** : le bandeau et les titres sentent le clic et le glissement, pour qu'un simple clic ne commence rien ; ce qui est tenu est un payload de `DragAndDrop`, qu'egui oublie à Échap. La marque est peinte après les tuiles ; la vue tenue est atténuée. Un relâchement perdu (hors de la fenêtre) abandonne, comme pour les arbres.

## Risks / Trade-offs

- [Les zones d'une petite vue sont étroites] → elles sont des parts de la vue, non des points ; seule la bande de la fenêtre a une épaisseur fixe.
- [La marque ne montre pas la taille finale] → elle montre le côté ; la fenêtre montre le résultat au relâchement, et une séparation le corrige.
- [Pas d'annulation d'un geste] → comme les autres gestes de la disposition : le geste inverse, ou Recharger.
