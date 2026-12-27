# Conception : des vues empilées en onglets

## Context

`window.content` est un arbre de splits dont les feuilles sont des vues (`Content` dans `ortelia-config`, `LayoutNode` dans `ortelia-presentation`), dessiné par egui_tiles 0.18. La présentation tient les parts ; l'interface dit ce que l'utilisateur a bougé. En mode design, le module `layout_editor` change le document de configuration, et la fenêtre principale suit par l'aperçu.

egui_tiles a un conteneur `Tabs`, vérifié dans ses sources (il n'est pas dans Context7) : il ne place que l'onglet actif, dessine chaque titre par `Behavior::tab_ui`, et ses titres défilent quand la largeur manque.

## Goals / Non-Goals

**Goals** : un conteneur de plus, traité comme les splits à chaque couche ; un onglet caché ne perd rien ; les gestes de la disposition valent dans une pile comme ailleurs.

**Non-Goals** : le glisser-déposer (`deplacer-vues`), fermer un onglet, les onglets conditionnels.

## Decisions

- **D398. `TabStack`, troisième genre de `Content`.** `{ "_type_": "TabStack", "id": …, "children": [ … ] }`. `Tabs` et `Tab` nomment déjà les onglets d'un formulaire dans `ortelia:app`, où un nom de classe est unique. Deux enfants au moins, comme un split : un seul onglet n'est qu'une vue avec un titre de trop. *Écarté* : une direction `tabs` d'un split, dont les poids et l'égalisation n'auraient pas de sens.
- **D399. Le titre est porté par l'enfant**, comme le poids : `title`, clé de libellé facultative de tout `Content`, sans effet hors d'une pile. Déplacer une vue ne demande alors ni objet intermédiaire ni conversion. *Écarté* : un objet `{ title, content }`, qui ajouterait un niveau dans l'arbre de la fenêtre de design et dans chaque geste. Par défaut, une vue a pour titre son identifiant, et un conteneur le titre de son premier enfant : `split-1` ne dirait rien.
- **D400. L'onglet courant est tenu par la présentation** (`TabStackNode`, un rang), comme les parts d'un split. Il n'est pas déclaré : c'est le premier à l'ouverture. L'intention `ShowTab { stack, tab }` nomme l'enfant par son identifiant. L'état de session le garde de même : `{ "id": "…", "tabs": { "current": "…" } }` dans `containers`.
- **D401. Quand la configuration change**, l'onglet courant est retrouvé par son identifiant ; s'il n'existe plus (vue renommée ou supprimée), l'onglet de même rang, ou le dernier, prend sa place. Le rang accompagne l'état en mémoire et n'est pas écrit dans le fichier. L'onglet courant n'ayant pas de valeur déclarée, celui de l'utilisateur est toujours gardé.
- **D402. Le conteneur `Tabs` d'egui_tiles**, dont l'onglet actif est remis à celui de la présentation avant chaque image ; après elle, une différence est un clic, traduit en `ShowTab`. Le titre est un `selectable_label` au rôle `Tab`, comme ceux d'un formulaire. Ctrl+Tab et Ctrl+Maj+Tab, qu'egui_tiles lit pour la pile sous le pointeur, passent par la même intention. Les noms d'accessibilité des flèches de défilement d'egui_tiles restent en anglais : la bibliothèque ne permet pas de les changer.
- **D403. Une vue cachée est préparée et reçoit les événements** comme les autres : la montrer ne demande aucun rattrapage, et une sélection partagée reste juste. Elle n'est ni placée ni dessinée. Aucun onglet ne passe devant de lui-même quand sa vue reçoit un objet : le geste de l'utilisateur ne doit pas changer ce qu'il regarde.
- **D404. Modifications non appliquées** : le titre d'un onglet dont un formulaire en a est précédé de `* `, comme le titre de la fenêtre pour des modifications non enregistrées ; la présentation compose le texte.
- **D405. « Dans un onglet »** est une cinquième entrée d'« Ajouter une vue » (`ArrangeIntent::AddTab`). Sur l'enfant d'une pile, la vue vient juste après lui dans cette pile ; sur une pile, à la fin ; ailleurs, une pile neuve prend la place du niveau et le contient avec la vue. Jamais de pile directement dans une pile par ce geste.
- **D406. Changer de conteneur** (`ArrangeIntent::SetLayout { container, layout }` : côte à côte, l'un sous l'autre ou en onglets) : split vers pile et pile vers split créent un objet de l'autre classe à la même place, y déplacent les enfants (`Edit::enclose`, `Edit::move_to`), puis suppriment l'ancien. L'identifiant, le poids et le titre passent au nouveau. Les objets des vues ne changent pas : leur configuration en cours et la sélection de la fenêtre de design restent.
- **D407. Le poids et le titre appartiennent à la place** : un split créé autour d'un onglet en prend le poids et le titre ; l'enfant qui remplace un conteneur réduit à lui en prend aussi les deux, mais garde son titre si le conteneur n'en a pas. Un titre sans libellé suit de même (`Edit::move_link`).
- **D408. Ordre des onglets** : `ArrangeIntent::MoveTab { tab, forward }` déplace l'onglet courant, nommé par son enfant, d'un rang ; l'entrée est grisée au bout. « Inverser l'ordre » reste aux splits.
- **D409. Fenêtre de design** : `TabStack` et `Split` héritent, dans `ortelia:app`, d'une classe abstraite `Container` qui porte `children` : une action de création par genre de contenu sous la fenêtre, et une sous un conteneur. La pile n'a pas de formulaire déclaré. Le champ `Titre de l'onglet` d'une vue, d'un split ou d'une pile a le bouton `+` du créateur `nouveau-texte`, par un descripteur sur `Content`, hérité.

## Risks / Trade-offs

- [Une vue cachée est recalculée à chaque révision] → même coût que si elle était visible ; les seuils de `table-bench` valent par vue.
- [Un titre déclaré hors d'une pile est sans effet, sans avertissement] → comme le poids du contenu de la fenêtre ; le libellé `Titre de l'onglet` le dit.
- [Formats 0.40 refusés] → pas de migration, comme aux formats précédents : changer `formatVersion` suffit.
