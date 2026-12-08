# Conception : menus

## Context

Voir `proposal.md` pour la motivation. État actuel :

- `ortelia-config` (`app.rs`) : `ActionDef` a deux variantes, `Create` et `Delete`, chacune avec `id`, `label` et `shortcut` répétés (serde ne combine pas `flatten` et `deny_unknown_fields`). Les widgets `Table` (`toolbar`, `contextMenu`) et `Tree` (`contextMenu`) portent des `Vec<String>`. `check.rs` résout ces listes en indices d'actions (`check_widget_actions`, `resolve_actions`), vérifie que chaque action peut s'appliquer au widget, que les raccourcis sont uniques dans le widget, et refuse `Ctrl+S` (`ReservedShortcut`, constante `SAVE_SHORTCUT` de `shortcut.rs`).
- `ortelia-presentation` : `MenuViewModel` décrit une barre figée (`file`, `file_entries`, `view`, `language`, `items`), construite par `AppState::menu()` à partir des textes d'Ortelia (`Message::MenuFile`, `ButtonSave`, `ButtonQuit`, `MenuView`, `MenuLanguage`). Le module `actions` donne le bandeau (`AppState::toolbar`), le menu contextuel (`AppState::context_menu`, actions applicables seulement) et les raccourcis d'une vue (`AppState::shortcuts`), en listes plates d'`ActionItem`. Les libellés des actions ne sont cherchés que pour les actions proposées (`proposed`).
- `ortelia-ui-egui` : `menu.rs` dessine la barre figée et lit Ctrl+S (`shortcut_intent`) ; `actions.rs` dessine le bandeau et le menu contextuel ; `lib.rs` lit les raccourcis de la vue focalisée avant Ctrl+S (`action_shortcuts`).

## Goals / Non-Goals

**Goals :**
- une seule structure d'entrées, de `app.json` à l'interface, pour la barre de menus, le bandeau et les menus contextuels ;
- toute la décision (libellé, grisé, masqué, élagage, intention d'un choix) dans la présentation, l'interface ne faisant que dessiner récursivement ;
- un menu par défaut qui reproduit exactement celui d'aujourd'hui : l'annuaire ne change pas à l'écran, et ses captures restent identiques ;
- préparer les actions de source (changement `sources`) : de nouvelles actions de la fenêtre, avec ou sans source nommée, n'auront qu'à s'ajouter à `ActionDef` et à l'exécution.

**Non-Goals :**
- pas d'état de menu dans la présentation (ouvert, survolé) : egui le garde ;
- pas de raccourci attaché à un `Menu` (mnémoniques `Alt+F`) ;
- pas de cache du modèle de la barre : il est reconstruit à chaque image, comme aujourd'hui.

## Decisions

### D78. Entrées de menu : une enum contenue, des actions citées

Dans `ortelia-config` :

```rust
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum MenuEntryDef {
    Menu(MenuDef),          // { label: String, entries: Vec<MenuEntryDef> }
    Item(ItemDef),          // { action: String }
    Separator(EmptyDef),    // {}
    Languages(EmptyDef),    // {}
}
```

Comme les conteneurs de la fenêtre (`Content`), c'est une enum à étiquette interne, et `Menu` est récursif par `Vec<MenuEntryDef>` (une `Vec` suffit à rompre la taille infinie, comme une `List<MenuEntry>` dans une classe Java). `Separator` et `Languages` lisent une structure vide avec `deny_unknown_fields`, pour refuser une clé en trop. `toolbar`, `contextMenu` et `window.menu` deviennent des `Vec<MenuEntryDef>`.

Après vérification, `CheckedMenuEntry` remplace l'identifiant d'une action par son indice dans `CheckedApp::actions` (`Item(usize)`), et garde la clé du libellé d'un `Menu`. `CheckedTable::toolbar`, `context_menu` et `CheckedTree::context_menu` deviennent des `Vec<CheckedMenuEntry>`. `CheckedWindow` reçoit `menu: Option<Vec<CheckedMenuEntry>>` (`None` : barre par défaut).

*Alternative écartée* : citer un `Menu` déclaré dans `actions` par son identifiant (une seule façon de citer). La récursion n'était pas lisible dans le fichier, et le séparateur devenait une pseudo-action.

### D79. Actions de la fenêtre `SaveAll` et `Quit`

`ActionDef` reçoit deux variantes, de structure `WindowActionDef { id, label: Option<String>, shortcut: Option<String> }`. `CheckedActionKind` reçoit `SaveAll` et `Quit`, et `CheckedAction::label` devient `Option<String>` (`None` : texte d'Ortelia, `Message::ButtonSave` ou `Message::ButtonQuit`). Une méthode `CheckedActionKind::needs_widget()` (vrai pour `Create` et `Delete`) sert à la vérification de la barre et à l'applicabilité.

Dans `ortelia-presentation`, l'applicabilité (`actions::target`, `applies`) traite les deux genres sans scope ni sélection : `SaveAll` s'applique quand l'application est modifiée (`OpenedApp::modified`) ; `Quit` toujours. L'exécution d'une action de la fenêtre donne l'intention existante : `SaveAll` → `Intent::Save`, `Quit` → `Intent::RequestClose`. L'entrée du modèle de menu porte directement cette intention (voir D81) : choisir `Enregistrer` dans un menu contextuel émet `Intent::Save`, sans passer par `Intent::Action`. `Intent::Action { view, action }` reste réservé aux actions d'un widget.

*Alternative écartée* : une seule intention générique `Intent::Action { view: Option<String>, .. }`. Elle obligeait `run_action` à retrouver l'enregistrement et la fermeture, déjà traités par `Intent::Save` et `Intent::RequestClose` avec leurs boîtes.

### D80. Vérification des entrées et des raccourcis

Une fonction récursive de `check.rs` parcourt une liste d'entrées avec son endroit (`MenuPlace::View(id)` ou `MenuPlace::MenuBar`) et sa profondeur :
- un `Item` est résolu par la table des identifiants de `check_actions` (action inconnue ou en erreur : erreur qui cite l'endroit et l'action) ; un identifiant vu deux fois dans la même liste est refusé, mais pas dans deux listes différentes ;
- un `Menu` sans entrée, un `Languages` au premier niveau, et dans la barre de menus une entrée du premier niveau qui n'est pas un `Menu` ou un `Item` d'une action qui `needs_widget()`, donnent chacun une erreur ;
- les actions proposées par un widget sont toutes celles de ses entrées, sous-menus compris (fonction `CheckedMenuEntry::actions()`, itérateur en profondeur) : l'applicabilité au widget (`table_accepts`, `tree_children`) et l'unicité des raccourcis dans le widget s'appliquent à cet ensemble, comme aujourd'hui à la liste plate.

Les raccourcis : `ReservedShortcut` et le refus de `SAVE_SHORTCUT` disparaissent. Une nouvelle passe, après `check_actions`, compare le raccourci de chaque action de la fenêtre à ceux de toutes les autres actions (`WindowShortcutTaken { shortcut, actions }`). Sans `window.menu`, la barre par défaut est ajoutée à la comparaison comme une action `SaveAll` de raccourci `Ctrl+S` (nommée `SaveAll` dans l'erreur). `SAVE_SHORTCUT` reste dans `shortcut.rs`, pour la barre par défaut.

Nouvelles erreurs de `ConfigError`, chacune avec son message dans `config.ftl` (français et anglais), son bras dans `user_message()` et son exemple dans `message::samples()` : action inconnue dans une barre de menus, action d'un widget dans la barre, entrée hors d'un menu dans la barre, menu vide, `Languages` hors d'un menu, raccourci d'une action de la fenêtre partagé. Les erreurs des widgets (`UnknownAction`, `DuplicateAction` d'une liste…) gardent leur forme, avec la vue.

### D81. Un modèle de menu générique dans la présentation

`ortelia-presentation` (nouveau module `menu`) remplace `MenuViewModel` et les listes d'`ActionItem` par une seule structure :

```rust
pub enum MenuNode<'a> {
    Menu { label: Cow<'a, str>, enabled: bool, entries: Vec<MenuNode<'a>> },
    Item { label: &'a str, shortcut: Option<&'a str>, enabled: bool, intent: Intent },
    Separator,
    Language { name: String, selected: bool, enabled: bool, intent: Intent },
}
```

- `AppState::menu_bar() -> Option<Vec<MenuNode>>` : la barre (`None` sans application) ; les menus du premier niveau ont toujours `enabled: true`.
- `AppState::toolbar(view) -> Vec<MenuNode>` et `AppState::context_menu(view, row) -> Vec<MenuNode>` : mêmes nœuds pour le bandeau et le menu contextuel.
- Un seul constructeur récursif, avec un mode : `Show::Grey` (barre, bandeau : une entrée qui ne s'applique pas est `enabled: false` ; un sous-menu est grisé si aucune de ses entrées n'est active, récursivement) ou `Show::Prune` (menu contextuel : une entrée qui ne s'applique pas est omise ; un sous-menu vide est omis ; puis les séparateurs en tête, en fin ou doublés sont retirés). L'élagage se fait après la construction des enfants, pour qu'un sous-menu vidé ne laisse pas un séparateur orphelin.
- L'intention de chaque `Item` est calculée par la présentation : `Intent::Action { view, action }` pour une action d'un widget (la vue qui porte le menu), `Intent::Save` ou `Intent::RequestClose` pour une action de la fenêtre. Une `Language` porte `Intent::SetLanguage(code)`. Pendant une boîte, toute entrée est `enabled: false` (aujourd'hui seul Enregistrer l'était).
- La barre par défaut est un `Vec<CheckedMenuEntry>` construit une fois par `AppState` à l'ouverture (`Menu` « Fichier » : `SaveAll` avec Ctrl+S, `Quit` ; `Menu` « Affichage » : `Menu` « Langue » : `Languages`), avec deux actions implicites ajoutées après celles de `app.json`. Leurs libellés sont des textes d'Ortelia : le libellé d'un `Menu` est donc une `enum MenuLabel { Key(String), Text(Message) }`, résolu dans la langue courante. Ainsi la barre par défaut et une barre déclarée passent par le même code.

Les libellés : `Action::relabel` cherche les libellés des actions citées par une entrée, de la barre comprise (`proposed` parcourt aussi `window.menu`), et ceux des `Menu` déclarés, dans le même `LabelLookup` : une clé manquante est signalée une fois et montrée `#clé#`. Les clés des `Menu` sont ajoutées aux clés citées, pour l'avertissement « Clé qui ne désigne rien » (calculé dans `ortelia-config`, avec les autres clés libres).

*Alternative écartée* : trois types différents (barre, bandeau, menu contextuel). La récursion et l'élagage seraient écrits trois fois.

### D82. Raccourcis : la fenêtre puis le widget

`AppState::shortcuts(view)` garde son rôle pour les actions d'un widget, sur l'ensemble des actions de ses entrées (sous-menus compris). Une nouvelle `AppState::window_shortcuts() -> Vec<(Shortcut, Intent)>` donne les raccourcis des actions de la fenêtre citées par au moins une entrée (barre, par défaut ou déclarée, bandeaux, menus contextuels) et qui s'appliquent, du plus précis au moins précis ; vide pendant une boîte.

Dans `ortelia-ui-egui`, `draw_main_window` lit d'abord les raccourcis de la fenêtre (`menu::window_shortcut_intents`, qui remplace `shortcut_intent`), puis ceux de la vue focalisée. Ceux de la fenêtre se lisent exactement (voir plus bas) : ils ne prennent ni un Ctrl+Maj+S déclaré par un widget, ni ne laissent un Ctrl+N d'un widget, qui ignore la Maj en trop, prendre un Ctrl+Maj+N de la fenêtre (ordre inverse d'abord prévu, changé après la relecture du code). Ils se lisent même quand un champ de saisie a le focus, comme Ctrl+S aujourd'hui, mais seulement s'ils ont Ctrl ou Alt : une touche seule (`Suppr`, une lettre) reste au champ. La conversion en `KeyboardShortcut` reste `actions::keyboard_shortcut`. Comme aujourd'hui, une combinaison avec Maj ou Alt en trop n'est pas prise (`!input.modifiers.shift` quand le raccourci n'a pas Maj…) : une fonction commune `consume_exact` évite qu'un Ctrl+Maj+S non déclaré déclenche `SaveAll`.

### D83. Dessin récursif dans l'interface

`ortelia-ui-egui` (module `menu`) a une seule fonction `draw_entries(ui, &[MenuNode]) -> Option<Intent>` :
- `Item` : `egui::Button::new(label).shortcut_text(..)`, ajouté par `ui.add_enabled(enabled, ..)` ; un clic renvoie son intention et ferme le menu (`ui.close()`) ;
- `Separator` : `ui.separator()`, horizontal dans un menu, vertical dans le `horizontal_wrapped` du bandeau ;
- `Menu` : `ui.add_enabled_ui(enabled, |ui| ui.menu_button(label, |ui| draw_entries(ui, entries)))`. Dans egui 0.37, `Ui::menu_button` donne un sous-menu quand il est appelé dans un menu (`menu::is_in_menu`) et un bouton déroulant ailleurs (`MenuButton`), ce qui couvre le sous-menu du menu contextuel, celui de la barre et le bouton déroulant du bandeau ;
- `Language` : `ui.radio(selected, name)`, comme aujourd'hui.

La barre (`draw_menu_bar`) appelle `menu_button` pour chaque `Menu` du premier niveau dans `egui::MenuBar`, puis `draw_entries`. Le bandeau (`ViewActions::draw_toolbar`) appelle `draw_entries` dans son `horizontal_wrapped` : un `Item` y garde son infobulle de raccourci (`on_hover_text`) plutôt qu'un `shortcut_text`, comme aujourd'hui ; la fonction prend donc un paramètre `Place::Menu` ou `Place::Toolbar`. Le menu contextuel (`ViewActions::context_menu`) appelle `draw_entries` dans `Response::context_menu`, seulement si la liste élaguée n'est pas vide. Les intentions d'un widget, aujourd'hui des identifiants d'actions (`chosen: Vec<String>`), deviennent des `Intent` portés par les nœuds.

### D84. Exemples

- `examples/annuaire/app.json` : `formatVersion` `0.17`, `toolbar` et `contextMenu` en `Item`, pas de `window.menu`. L'écran ne change pas : les captures de l'annuaire restent identiques.
- `examples/model-editor/app.json` : actions `enregistrer` (`SaveAll`, `Ctrl+S`, sans libellé) et `quitter` (`Quit`, sans libellé) ; `window.menu` avec `menu.fichier` (Enregistrer, séparateur, Quitter) et `menu.affichage` (`menu.langue` : `Languages`) ; menu contextuel de l'arbre : `Menu` `menu.nouveau` (les neuf créations), `Separator`, `Item` `supprimer`. Libellés `menu.fichier`, `menu.affichage`, `menu.langue`, `menu.nouveau` en français (`Fichier`, `Affichage`, `Langue`, `Nouveau`) et en anglais (`File`, `View`, `Language`, `New`). Les libellés des créations ne changent pas (`Nouvelle classe`…).
- `xtask gen-data` recopie `examples/annuaire/app.json` sans le lire : rien à changer.

### D85. Documents

`docs/architecture-couches.md`, § 16 « Actions », reçoit un paragraphe « Menus » (entrées contenues, actions citées, barre déclarée ou par défaut, gris ou élagage, actions de la fenêtre, raccourcis de la fenêtre) et les décisions D78 à D83 sous une forme courte. `CLAUDE.md` : état (changement `menus` fait), format 0.17 des exemples, conventions egui (dessin récursif des menus, `menu_button` en sous-menu ou bouton déroulant, raccourcis de la fenêtre). `docs/feuille-de-route-editeur-modeles.md` : avancement de l'incrément 12.

## Risks / Trade-offs

- [Le modèle de la barre est reconstruit à chaque image, avec des `String` pour les noms de langue] → c'est déjà le cas aujourd'hui ; les menus ont quelques dizaines d'entrées. Les libellés sont empruntés (`&str`) aux libellés gardés par `AppState`.
- [Le menu contextuel élagué est calculé au clic droit et tant qu'il est ouvert, sous-menus compris] → même coût qu'aujourd'hui, plus un parcours de quelques entrées ; l'applicabilité d'un `Delete` sur 100 000 objets sélectionnés reste celle d'`applies`, sans copie.
- [Un sous-menu grisé dans le bandeau n'ouvre rien, et ne dit pas pourquoi] → comportement d'egui pour un bouton désactivé, cohérent avec les boutons grisés.
- [L'ordre de lecture des raccourcis (widget puis fenêtre) laisse un widget prendre une combinaison qu'une action de la fenêtre a aussi] → impossible : la vérification refuse qu'une action de la fenêtre partage son raccourci avec une autre action (D80).
- [Le test de sous-menu dans egui_kittest dépend du survol ou du clic pour ouvrir le sous-menu] → `Node::click` sur l'entrée du sous-menu suffit (comme pour « Langue » aujourd'hui), puis deux images avant de chercher ses entrées.

## Migration Plan

Aucune migration de fichiers : `app.json` 0.16 est refusé avec l'erreur de version habituelle (pas de migration des versions antérieures). Les deux exemples et les `app.json` écrits par les tests sont réécrits dans ce changement. Le JSON Schema est régénéré (`cargo xtask gen-schemas`).
