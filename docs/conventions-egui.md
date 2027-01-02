# Conventions egui 0.37

À lire avant de toucher à `ortelia-ui-egui`. Ce document donne les règles à suivre et les pièges rencontrés ; le reste se lit dans le code, dont chaque module décrit ce qu'il dessine.

L'API d'egui change à chaque version mineure : vérifier dans Context7, ou dans les sources des crates (`~/.cargo/registry/src/*/egui-0.37.*`), plutôt que de supposer. La documentation d'`egui_tiles` n'est pas dans Context7 : lire ses sources (`egui_tiles-0.18.*`).

## Principes

- **Mode immédiat.** L'interface est redessinée à chaque image par `eframe::App::ui(&mut self, ui, frame)` (et non plus `update(ctx)`). L'état vit dans la présentation, pas dans les widgets.
- **Ne rien calculer.** Un widget lit un view-model et émet une intention construite par une méthode de ce view-model (`FormRef::type_intent`, `toggle_intent`, `choose_intent`…). Il ne calcule pas la valeur suivante d'une case.
- **Émettre seulement un changement.** `egui_tiles` et les tables signalent un redimensionnement à chaque image tant que la séparation est tenue : comparer à la valeur de la présentation avant d'émettre, sinon les images s'enchaînent sans fin.
- **Aucun texte affiché en dur** : les textes viennent des catalogues, par la présentation.

## API d'egui 0.37

- Panneaux : `egui::Panel::left(..)`, `Panel::top(..)`, `Panel::bottom(..)`, puis `CentralPanel`, tous affichés avec `.show(ui, ..)`. `SidePanel`, `TopBottomPanel` et `show_inside` sont obsolètes.
- `egui::Id::new` est obsolète. Un identifiant global s'écrit `scope::id(ctx, ..)`, jamais `Id::unique` seul : la fenêtre principale et la fenêtre de design partagent la mémoire d'egui.
- `TextEdit::horizontal_align` est obsolète : `align(Align2::..)`.
- Polices : les emoji et symboles ne sont plus inclus par défaut, d'où la feature `monochrome_emoji_fonts`. Certains manquent encore (`▲`, `▼`), et egui_kittest panique sur un glyphe absent : vérifier la police (`fc-query` sur celles d'`epaint_default_fonts`). Symboles employés : `⏶`, `⏷`, `⏵`, `⏴`, `✖`, `📆`.
- Aspect commun à toute l'application : le régler une fois par contexte, au premier dessin, pour chaque thème (`Context::style_mut_of`), puis le donner au `Ui` déjà créé (module `look`).
- `Label` ne sait que couper un texte à sa première ligne ou le montrer en entier. Pour un nombre de lignes donné, le mettre en page soi-même (`TextWrapping::max_rows`), avec l'alignement de la colonne dans `LayoutJob::halign` : la mise en page centrée d'une cellule ne centre pas les lignes entre elles.
- Titre de la fenêtre : `ViewportBuilder::with_title` au départ, puis `ViewportCommand::Title`, une fois par changement (`TitleTracker`).

## Accessibilité et noms

Chaque widget a un nœud AccessKit : c'est par lui que les tests le trouvent.

- Un bouton sans texte, l'entrée vide d'une liste, une image cliquable se nomment par `Response::accessible_name` : egui_kittest refuse un bouton ou une liste sans nom.
- Les zones ont un rôle, où les tests cherchent leurs widgets : `Tree`, `Table`, `Form`, `Banner`, `TitleBar`, `Dialog`, `ListBox`, `Tab`.
- L'infobulle d'un widget devient la description de son nœud (`accesskit_node().description()`).
- Le texte d'un `Label` est la *valeur* (`value()`) de son nœud, non son nom.

## Lignes : tables et arbres (modules `rows`, `table`, `tree`)

- `TableBuilder::body.rows(..)` ne dessine que les lignes visibles. egui garde les largeurs sous l'`id_salt` de la table.
- **Sélection.** `row.set_selected(..)` *avant* les cellules, `row.response().clicked()` *après* elles. Les textes des cellules sont des `Label::selectable(false)` : un label sélectionnable prend le clic, et la ligne ne le voit pas. Ctrl est `modifiers.command`.
- **Focus.** Une zone focalisable qui ne sent pas les clics (`Sense::focusable_noninteractive()`) doit être enregistrée à chaque image, sinon egui lui retire le focus. `Memory::set_focus_lock_filter` lui garde les flèches ; il ne prend effet qu'une image après la prise du focus.
- **Hauteur.** `TableBuilder` donne au moins 200 points aux lignes qui défilent : dans une vue, toujours `min_scrolled_height(0.0)`, sinon les dernières sont coupées.
- **Défilement.** `scroll_to_row(row, None)`, une seule fois, quand un compteur de la présentation change (`rows::counter_changed`).
- **Arbre.** C'est une table d'une colonne dans une `ScrollArea::horizontal` : un long libellé fait défiler au lieu d'être coupé. `draw_node_rows` est partagée par l'arbre d'une vue, la boîte de choix et un contenu en arbre. Le triangle est un bouton : la ligne ne voit pas son clic.
- **Cellule à icône.** Une colonne à icône garde `CELL_ICON_ROOM` points à gauche, icône ou non, pour que les textes restent alignés.

## Courbe (module `chart`)

- **Bornes et gestes.** `egui_plot` garde les siens dans la mémoire d'egui, et agit sur les deux axes : ils sont tous désactivés, et les bornes de la présentation données à chaque image par `set_plot_bounds_x` et `_y`.
- **Graduations.** `x_grid_spacer` reçoit celles de la présentation. `egui_plot` pâlit une graduation, texte compris, selon son `step_size` : leur en donner un grand, le même pour toutes. Il ne coupe ni n'écarte un texte trop près du bord : le module le retire.
- **Trou.** Une `Line` relie tous ses points : une ligne par suite.
- **Survol.** `allow_hover(false)` sur chaque ligne : sinon, le point le plus proche se cherche parmi tous, à chaque image. Celui que l'on montre vient de la présentation.
- **Seuils.** `HLine` trace la ligne, sous la courbe. Son texte est placé par le peintre après le tracé : `egui_plot` ne sait pas écarter deux textes voisins.
- **Marques de la sélection.** Dessinées par le peintre après le tracé, avec sa transformation : `Points` ne règle pas l'épaisseur d'un anneau. Une bande passe par `Span`, pour rester sous la ligne.
- **Clics.** `clicked()` est vrai aussi au second clic d'un double-clic, et au troisième d'un triple.
- **Accessibilité.** `egui_plot` ne crée pas de nœud nommé : `widget_info` sur sa réponse, avec le rôle `GraphicsDocument`.

## Icônes et images (module `icon`)

- Les octets des SVG sont donnés à egui par `ctx.include_bytes("bytes://…")` : le chargeur est alors synchrone, l'image paraît dès la première image et les captures restent déterministes. Ne pas utiliser `file://`, lu en tâche de fond.
- Une image est tramée à la taille de l'écran ; un même URI à deux tailles donne deux textures.
- Un URI est oublié par `ctx.forget_image` avant d'être donné avec d'autres octets. L'image d'un fichier porte un numéro et une version dans son URI.
- Les images d'une boîte fermée sont libérées au début de l'image suivante (`image_chooser::release_closed`) ; celles que l'arbre montre aussi se réenregistrent à leur dessin.

## Formulaire (modules `form`, `form::content`, `form::table`, `form::tree`, `form::buttons`, `form::split`)

- **Placement.** Chaque cellule est dessinée dans un `Ui` enfant (`new_child`, qui ne réserve rien) ; la place de toute la grille est réservée à la fin par `allocate_rect`. Une cellule sans placement (élément masqué) n'est ni mesurée ni dessinée. La grille a une marge de 4 points (`GRID_MARGIN`), place du cadre d'un champ en erreur.
- **Saisie.** Un `TextEdit` travaille sur une copie locale du texte donné par la présentation, avec un `id_salt` stable. `changed()` émet la frappe, `lost_focus()` (aussi à Entrée) la valide. L'intention est appliquée avant l'image suivante : la frappe ne saute pas.
- **Identifiants.** Les widgets d'une ligne sont nommés par l'objet (`RowLine::key`), jamais par la place : un tri, un filtre ou la copie du contenu dans un brouillon ne doivent ni perdre le focus ni mêler deux saisies.
- **Boutons après un champ** (`…`, `+`, calendrier) : le widget est dessiné dans la largeur disponible moins celle des boutons ; la largeur minimale de la cellule les compte.
- **Erreur d'un champ** : cadre tracé après le dessin, hors du widget (`rect_stroke`, `StrokeKind::Outside`), messages en infobulle, y compris pour un champ désactivé (`on_disabled_hover_text`).
- **Ligne de contenu** : chaque champ est une boîte de taille connue d'avance (`allocate_ui_with_layout`), pour que `horizontal_wrapped` passe à la ligne avant lui.
- **Contenu en table ou en arbre** : il défile seul. S'il a une fiche, sa taille vient de la présentation, ou d'une taille de départ, et n'est bornée qu'au dessin : elle ne dépend jamais de ce qui est mesuré dans la fiche ni du nombre de lignes, sinon la liste bougerait à chaque sélection.
- **Titres d'onglets** (module `tabs`) : le même dessin pour un formulaire, une pile de la fenêtre et la boîte d'images. Le contour est un rectangle arrondi dont le bas est coupé par le rectangle de découpe ; il est dessiné sous le texte, entre les deux temps d'un `WidgetAtom` (`allocate`, puis `paint`). La ligne sous les titres s'interrompt sous le titre courant.
- **Boutons d'une liste en colonne** (module `form::buttons`) : la colonne est prise sur la place de la liste, jamais sur celle de la fiche. Sa largeur (`column_room`) compte dans les largeurs minimales, et sa hauteur dans celle de la liste, qui n'est donc jamais plus basse que ses boutons.
- **Séparation d'une liste et de sa fiche** : elle suit la position du pointeur, moins l'écart où il l'a prise, et non ses déplacements ; au-delà d'une butée, elle attend qu'il revienne. Elle a `Sense::CLICK | Sense::DRAG`, sans focus, pour la même raison que les lignes d'une table.
- **Tab dans une table** : le `TableBuilder` a `Sense::CLICK`, sans focus, et les boutons d'une cellule aussi ; sinon Tab s'arrêterait sur chacun.
- **Table en textes** (module `form::table::texts`) : ses cellules ne sont pas des widgets. Le clic est celui de la ligne, et la table a une seule zone de focus, comme une vue table ; une ligne ajoutée donne le focus au premier champ de sa fiche.
- **Sélection d'une ligne** modifiable sur place : au moment où l'on presse le bouton ou que le widget *prend* le focus (`gained_focus`), jamais tant qu'il l'*a* (`has_focus`).

## Boîtes et fenêtres surgissantes

- Une boîte est un `egui::Modal` à identifiant fixe. `ModalResponse::should_close()` est vrai pour Échap *et* pour un clic à côté : une boîte où l'on saisit lit Échap elle-même (`is_top_modal`, `any_popup_open`), pour ne pas perdre la saisie sur un clic.
- Le premier champ prend le focus une fois par ouverture (numéro donné par la présentation), hors de la passe de mesure (`is_sizing_pass`), où les widgets sont désactivés.
- Une infobulle ne peut pas contenir de `ScrollArea` : egui la ferme au premier tour de molette. Un long texte va dans un `Popup`.
- Le calendrier est un `Popup` en `IgnoreClicks`, dont le clic dehors est détecté à part : sinon, un clic dans une de ses listes, autre popup, le fermerait. Le `DatePickerButton` d'egui_extras est écarté : ses textes sont en anglais dans la bibliothèque.
- La palette d'un champ de couleur (module `color_field`) est un `Popup` ordinaire, dont l'état reste dans la mémoire d'egui, comme celui d'une liste déroulante. Le sélecteur de couleur d'egui est écarté pour la même raison que son calendrier. Un curseur tenu sans bouger n'émet rien : une intention par image redessinerait sans fin.

## Menus et raccourcis (modules `menu`, `actions`)

- La barre, le bandeau et les menus contextuels sont dessinés par une seule fonction récursive, `draw_entries`, sur des `MenuNode`.
- Un clic sur une entrée appelle `ui.close()`, qui ferme tout le menu.
- Le menu contextuel d'une ligne est calculé pour la sélection que le clic droit va produire, et seulement attaché s'il n'est pas vide.
- `consume_shortcut` ignore Maj et Alt en trop : lire les raccourcis du plus précis au moins précis. Ceux de la fenêtre se lisent d'abord, exactement (`consume_exact`) ; pendant une saisie, seuls ceux qui ont Ctrl ou Alt agissent.

## Disposition (module `layout`)

- `egui_tiles` ne fait que placer : `is_tile_draggable` renvoie faux et `simplification_options` renvoie `SimplificationOptions::OFF`, sinon il fusionne deux splits de même direction ou supprime celui qui n'a qu'un enfant.
- L'arbre est reconstruit à chaque `AppState::generation`. L'onglet actif d'une pile est remis à celui de la présentation avant chaque image ; après elle, une différence est un clic.
- egui_tiles n'a qu'une taille minimale, commune aux largeurs et aux hauteurs : `layout/limits.rs` corrige les parts après un déplacement, pour garder deux lignes.
- egui_tiles ne dit pas quand une séparation est relâchée : `SplitReleased` est émis à la première image sans bouton enfoncé.
- La ligne sous les titres d'une pile est dessinée dans `tab_bar_trailing_ui`, appelé après le dernier titre, et découpée à la place de la pile (`Tiles::rect`) : dans la zone qui défile, elle s'arrêterait avant les flèches.

## Glisser-déposer

- Ce qui est tenu est un payload de `DragAndDrop`, qu'egui oublie à Échap et au relâchement. Il porte l'identifiant de son origine : egui partage ce payload dans toute la fenêtre, et un autre widget pourrait le recevoir.
- La place vient de la présentation, d'après les rectangles dessinés ; ne pas se fier à `contains_pointer` pendant un glissement.
- **Entre fenêtres natives**, le payload est commun, mais pas la souris : seule la fenêtre où le bouton a été enfoncé la reçoit, même hors de ses bords, et le bouton paraît relevé dans les autres. Elle seule peut donc oublier ce qui est tenu. La lire pendant son dessin : egui efface le payload à la fin de l'image du relâchement.
- Au relâchement, lire `interact_pos` : sous X11, `latest_pos` est déjà vide.
- `inner_rect` est en points de sa fenêtre, `zoom` compris : le multiplier par les `pixels_per_point` de celle-ci (`input_for`) pour comparer deux fenêtres. Il manque sous Wayland.
- Près d'un bord, donner un nouveau décalage de défilement seulement s'il change.

## Autres fenêtres (modules `child_window`, `windows`, `design`)

- `show_viewport_immediate`, après la fenêtre principale et par les mêmes fonctions de dessin. Son contenu est dans un `push_id` au nom de la fenêtre : ses panneaux ont ainsi d'autres identifiants que ceux de la principale.
- Chaque fenêtre a ses touches, son focus et ses menus : ce qui se lit dans `ctx.input` ou `ctx.memory` vaut pour celle qui est dessinée.
- Le constructeur (`ViewportBuilder`) garde la taille et la position de l'ouverture : un changement déplacerait la fenêtre sous la main de l'utilisateur.
- Une fenêtre qui n'est plus montrée se ferme. À sa croix, toujours `CancelClose` : la présentation décide.
- La taille est gardée pour un zoom de 1 et divisée par `zoom_factor()` à l'ouverture ; une position hors de tous les moniteurs est ignorée. Sous Wayland, la position n'est ni lue ni rendue.
- Passer devant : `ViewportCommand::Minimized(false)` puis `Focus`, une fois par demande, comptée par la présentation.

## Système

- **Fermeture.** Si `close_requested()` et des modifications non enregistrées, envoyer `ViewportCommand::CancelClose` et émettre `RequestClose`. Une fermeture demandée par la présentation n'est jamais annulée.
- **Boîte de fichier** (`file_dialog`). `rfd::AsyncFileDialog`, attachée à la fenêtre principale (eframe ne donne pas les autres : demandée depuis une autre, elle n'est attachée à rien, et cette fenêtre est désactivée jusqu'à la réponse), attendue sur un fil à part ; la réponse revient par un canal. L'appel synchrone figerait la fenêtre. Sous Linux, sans portail ni `zenity`, `rfd` répond comme une annulation.
- **Autre programme** (`file_opener`). Sous Windows, `rundll32.exe shell32.dll,OpenAs_RunDLL <chemin>` par `raw_arg` : des guillemets feraient partie du chemin.

## Tester l'interface

- `recorder_of` enregistre les intentions, `dispatcher_of` (module `tests`) les applique après chaque image : le second pour ce qui dure plusieurs images, comme plusieurs caractères tapés.
- Aucun test n'ouvre une boîte du système : `OrteliaApp::new` reçoit une `ScriptedChooser` et un `ScriptedOpener`.
- egui_kittest joue une image par événement, au pas de 0,25 s : un double-clic demande `with_step_dt(0.05)`.
- Un modificateur se tient par `Event::ModifiersChanged` dans une image à part : `Node::click_modifiers` le relâche trop tôt.
- Un nœud sans rectangle se clique par `click_accesskit`.
- Un menu contextuel demande deux images après `Node::click_secondary`.
- `hold` (module `tests`) presse le bouton et déplace le pointeur sans relâcher.
- Le même nom paraît souvent à plusieurs endroits (arbre, table, bandeau) : chercher dans la zone (`get_by_role(Role::Tree).get_by_label(..)`). L'infobulle d'une cellule donne aussi son texte à un nœud : filtrer par le rôle `Label`.
- Une cellule ou une ligne hors de vue n'a pas de nœud. La fenêtre de design des tests fait 1000 × 700 points ; `in_high_design` l'ouvre plus haute.
- Lire les positions dans les rectangles des nœuds, jamais en partant du haut de la fenêtre.
- La demande de fermeture du système s'injecte dans `harness.input_mut().viewports` (`ViewportEvent::Close`) ; les commandes envoyées se lisent dans `harness.output().viewport_output`.
- Une autre fenêtre que la principale est intégrée en `egui::Window`. Pour son clavier, sa croix, sa taille ou son focus, `NativeWindows` (tests du module `windows`) tient le rôle d'eframe par `set_immediate_viewport_renderer` : chaque fenêtre y a ses propres entrées. Ses commandes sortent avec celles de la fenêtre principale.
- Une application ouverte en mode design doit garder son dossier : sans ses icônes, l'aperçu est figé.
- Dans une capture, sélectionner par l'intention plutôt que par le pointeur, dont le survol montre une barre de défilement.
