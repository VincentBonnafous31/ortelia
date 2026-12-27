# Conception : disposer la fenêtre par un clic droit

## Context

Voir `proposal.md` pour la motivation. Ce qui existe et sert ici :

- La configuration éditée est un document de l'application de design (branche `/application`), et la fenêtre principale la suit à chaque révision validée, en gardant ses données quand seule la disposition change (`AppContext::reconfigure`, D247 à D256).
- `Store::detach` et `attach_at` (`ortelia-model`) déplacent déjà un objet dans un brouillon. Le Document, lui, n'a pas de déplacement : ni opération, ni changement dans le journal.
- Un menu est une liste de `MenuNode` que donne la présentation et que dessine une seule fonction récursive (D78 à D83).
- L'interface émet `SplitResized` à chaque image tant qu'une séparation bouge.

## Goals / Non-Goals

**Goals :** des gestes qui passent tous par une transaction du document de configuration, sans état propre à la disposition ; des opérations du Document que `deplacer-vues` reprendra telles quelles.

**Non-Goals :** voir « Hors périmètre » de la proposition. Pas d'annulation, et pas de journal rejoué.

## Decisions

### D374. Un déplacement dans le journal du Document

`Edit::move_to(objet, parent, référence, position)` et `Change::Moved { obj, from, to }`, où une place est un conteneur, une référence et une position (`ortelia-model`). La règle est celle de `Store::can_move_to`, déjà partagée avec le brouillon.

L'objet garde son identifiant : la fenêtre de design garde sa sélection, ses nœuds dépliés et la copie de travail de la vue déplacée. Les lecteurs du journal reçoivent le nouveau cas : sources modifiées et noms (`touches`, `touches_names`, `ortelia-service`), contenu d'un brouillon changé ailleurs (`changes_content`, `ortelia-presentation`). Un `match` exhaustif les désigne au compilateur.

*Alternative écartée :* copier `window.content` dans un brouillon et l'appliquer (`Edit::apply_drafts`), sans rien ajouter au Document. Tous les objets de la disposition seraient remplacés à chaque geste : sélection et saisie perdues dans la fenêtre de design.

### D375. Envelopper, et remplacer un conteneur par son enfant

`Edit::enclose(objet, classe, référence)` met à la place de l'objet un objet neuf qui le contient ; `Edit::replace_by_child(conteneur, enfant)` fait l'inverse et supprime le reste. Ce sont des opérations entières, car `window.content` est une référence simple : elle est occupée, donc ni une création puis un déplacement, ni l'inverse, n'y sont possibles séparément.

Le journal les note par les changements ordinaires, `Created` puis `Moved`, ou `Moved` puis `Deleted`. Dans une référence simple, les deux objets y ont alors la position 0. C'est la seule entorse à un journal que l'on pourrait rejouer pas à pas ; elle est écrite dans la documentation de `Moved`.

### D376. Le geste est une intention, appliquée par l'application de design

`Intent::Arrange(ArrangeIntent)` désigne vues et splits par leur identifiant. L'application vérifie que la disposition est modifiable, puis fait la transaction dans le document de l'application de design (`with_design`, le passage commun des gestes de la fenêtre principale vers la fenêtre de design). Validation, problèmes, titre et aperçu suivent comme après tout autre changement, sans code de plus.

Le code est dans un module `layout_editor` de `ortelia-presentation`, bâti comme `label_sync` : une structure d'indices de classes et de propriétés du modèle `ortelia:app`, puis une fonction par geste.

### D377. Quand la disposition est modifiable

La fenêtre principale doit montrer la configuration éditée, sinon un identifiant cliqué pourrait ne plus rien désigner. Trois états, donnés par une seule fonction : modifiable ; aperçu figé (`stale`), où le menu mène à la boîte des raisons ; occupé (saisie non appliquée dans la fenêtre principale, qui retiendrait l'aperçu, ou boîte ouverte dans la fenêtre de design), où une entrée grisée le dit.

*Alternative écartée :* n'ouvrir aucun menu. L'utilisateur ne saurait pas pourquoi le geste a disparu.

### D378. Toujours un nouveau split

« Ajouter une vue » enveloppe le niveau choisi, même dans un split de même direction. Le geste a donc un seul effet, qui se voit d'avance : cette place est coupée en deux. On obtient les splits imbriqués de l'annuaire.

*Alternative écartée :* insérer dans le split parent quand sa direction convient. Toutes les tailles voisines changeraient, et l'effet dépendrait d'un objet que l'on ne voit pas.

### D379. Poids

Le nouveau split prend le poids du niveau enveloppé, qui passe à 50 comme la vue ajoutée. À l'inverse, l'enfant qui prend la place de son split en prend le poids. « Égaliser » retire les poids : leur absence veut déjà dire « parts égales ».

Une séparation déplacée donne des pourcentages entiers (plus grand reste, au moins 1), lisibles dans `app.json`. La séparation peut donc bouger de quelques points au relâchement. L'écriture attend la fin du geste : chaque écriture reconstruit la disposition, ce qui casserait un geste en cours.

L'intention `SplitReleased { split }` la déclenche. Elle ne dépend pas de D377 : elle écrit dès que le split a les mêmes enfants dans la configuration éditée (sauf pendant la fermeture de la fenêtre principale, où l'application de design ne reçoit plus rien). Sinon, un second déplacement pendant une saisie serait perdu, les poids du premier l'emportant à la reconstruction.

La présentation donne aussi ces parts à la fenêtre et augmente sa génération : si les poids écrits sont ceux qui étaient déjà déclarés, l'aperçu ne changerait rien, et la fenêtre garderait des parts non arrondies.

### D380. Supprimer une vue

Une boîte de la fenêtre principale (`DialogKind`), avec les textes existants « Supprimer » et « Annuler ». La vue est cherchée de nouveau par son identifiant à la confirmation : la fenêtre de design reste utilisable derrière la boîte. Un canal qui ne sert plus reste déclaré : le retirer changerait ce que l'utilisateur n'a pas désigné.

### D381. Configurer

Le broker de l'application de design donne un événement de sélection à toutes ses vues qui reçoivent un canal (`broker::deliver_to_all`) : son arbre et son formulaire, comme après un clic. Rien ne nomme ces vues dans le code. La fenêtre passe devant par le compteur qui sert déjà à ses questions (`design_questions`). Un split ajouté est déplié dans l'arbre de design, pour ne pas cacher ce qu'il enveloppe.

### D382. Entrées de menu propres à Ortelia

Les entrées sont des `MenuNode`, dessinées par `draw_entries`. Leur texte n'est pas toujours emprunté à l'état (`Vue : personnes`) : il devient un `Cow<'a, str>`, qui tient soit un emprunt, soit un texte à lui, sans copie pour les menus existants. En Java, ce serait un simple `String` ; ici, le type évite d'allouer à chaque image. Un `Menu` porte aussi, facultatif, l'identifiant du niveau à entourer.

`AppState::context_menu(vue, ligne)` ajoute ces entrées à celles de l'application. Les textes sont dans `ui.ftl`, dans les deux langues.

### D383. Un seul menu par vue en mode design

egui 0.37, API vérifiée dans Context7 et dans les sources de la version : `Response::container_context_menu` ouvre un menu pour un clic droit n'importe où dans un conteneur, même sur un widget qui prend les clics. En mode design, la vue entière porte le menu ; une ligne de table ou d'arbre ne fait plus que dire laquelle a été cliquée. Hors du mode design, rien ne change.

*Alternative écartée :* garder le menu de chaque ligne et en ajouter un pour le reste de la vue : deux menus s'ouvriraient au même clic.

### D384. Contour d'un niveau

`draw_entries` rend l'identifiant du niveau dont le sous-menu est ouvert ; `layout` peint un cadre dans la couleur de sélection, sur le rectangle que donne egui_tiles 0.18 (`Tiles::rect`). Sans lui, `Split : split-2` ne dirait rien.

### D385. Fin du geste d'une séparation

egui_tiles signale un redimensionnement à chaque image où la séparation est tenue, et jamais son relâchement. L'interface retient le split dont elle a émis des parts, et émet `SplitReleased` à la première image sans bouton enfoncé.

### D386. Identifiants, vue vide et fenêtre vide

Le préfixe d'un identifiant donné (`vue-`, `view-`) vient du catalogue : ce nom appartient à l'utilisateur, dans la langue de sa fenêtre. L'identifiant montré dans une vue vide et le bouton du centre viennent de la présentation, qui ne les donne qu'en mode design ; l'interface ne connaît pas le mode.

## Risks / Trade-offs

- [Un geste s'applique tout de suite, sans annulation] → la suppression demande confirmation ; tout autre geste a son inverse dans le même menu ; « Recharger la configuration » reste.
- [`ortelia-model` gagne trois opérations] → tests de cohérence du Store après chacune, dans une liste et dans une référence simple. `deplacer-vues` s'en servira.
- [Le menu d'une ligne passe par un autre chemin en mode design] → les tests du menu contextuel sont joués dans les deux modes.
- [Les splits s'imbriquent beaucoup] → le contour montre lequel est désigné ; une suppression retire le split devenu inutile.
- [Une vue ajoutée ne montre rien] → son identifiant la désigne, et « Configurer… » mène à son widget, jusqu'au changement `nouvelle-vue`.

## Migration Plan

Aucune : ni `app.json`, ni les fichiers de modèle, ni l'état de session ne changent de format.

## Open Questions

Aucune.
