# Conception : broker-selection

## Context

Motivation et périmètre : voir `proposal.md`. Comportements attendus : voir les spécifications du changement (`event-broker`, et les deltas de `table-view`, `form-view`, `app-config`, `config-schemas`, `session-state` et `ui-snapshots`).

### L'existant

- **Une image en trois temps** (`ortelia-presentation`, `AppState`) :
  1. `prepare` met les index à jour ;
  2. le dessin lit l'état (`&AppState`) et rassemble des intentions ;
  3. `dispatch` applique chaque intention.

  L'interface ne tient jamais l'état pendant qu'elle le modifie.
- **Le Document n'a pas d'observateurs** (`architecture-couches.md`, D31). La présentation lit sa révision quand elle le décide. Le broker suit le même esprit : aucun abonnement de l'interface, aucun rappel.
- **La table n'a pas de sélection.** `TableRef::object(row)` donne l'objet d'une ligne affichée. Les lignes sont des positions dans `base`, la liste du document, triées puis filtrées.
- **Le formulaire a un objet montré**, que seul `AppState::set_form_object` change, appelé par les tests. `FormView::read` vérifie à chaque image que l'objet vit encore et qu'il est de la classe de la vue.
- **Les `ObjectId` ne sont jamais réutilisés**, même après une suppression : une sélection gardée par identifiant ne désigne jamais par erreur un autre objet.
- **Le format 0.6 de `app.json`** :
  - une vue (`ViewDef`) a un identifiant, un widget et, pour une table, un chemin `data` ;
  - `check_view` refuse une table sans `data`, et un `data` sur une vue vide ou un formulaire (`MissingData`, `UnexpectedData`) ;
  - les widgets de vue (`Widget` : `Table`, `Empty`, `Form`) et ceux des champs d'un formulaire (`FieldWidget`) sont deux énumérations distinctes ;
  - les formulaires sont déclarés par classe, dans `presentations` ;
  - serde refuse une clé inconnue (`deny_unknown_fields`) ou manquante, avec une erreur qui cite la clé, la ligne et la colonne.
- **Ce qu'offrent egui, egui_extras et egui_kittest 0.37.0**, vérifié dans leurs sources (registre Cargo de WSL2) et dans Context7 :
  - `TableBuilder::sense(Sense::click())`, `TableRow::set_selected(bool)` pour la surbrillance, et `TableRow::response()` pour les clics de la ligne ;
  - `TableBuilder::scroll_to_row(row, None)`, qui défile juste assez pour montrer la ligne ;
  - le focus du clavier : `Memory::request_focus`, `Memory::has_focus`, et `Memory::set_focus_lock_filter(id, EventFilter { vertical_arrows: true, .. })`. Sans ce filtre, egui utilise les flèches pour passer le focus d'un widget à l'autre. Un `TextEdit` garde les flèches par défaut ;
  - egui retire le focus à un identifiant qu'aucun widget n'utilise pendant une image (`Focus::end_pass`). Rien ne gère la navigation au clavier dans une table : elle est à écrire ;
  - pour les tests : `Node::click_modifiers(Modifiers)` et `Harness::key_press(Key)`.

## Goals / Non-Goals

**Goals :**
- Un broker sans état : il route, et ne garde rien. Pas de dernier événement par canal (`proposal.md`, hors périmètre).
- Toute la logique de la sélection (ancre, plage, flèches, filtre, retraits) et tout le routage dans `ortelia-presentation`, testés sans interface. L'interface ne fait que traduire les clics et les touches, surligner et défiler.
- Aucune nouvelle dépendance, aucun changement du format de l'état de session.

**Non-Goals :**
- Aucune file d'événements, aucun traitement différé : un événement est livré tout de suite (`event-broker`, « Livraison immédiate »).
- Aucune interface générique (un trait) de « widget qui reçoit » pour les plugins ou les widgets futurs : le `match` sur le contenu de la vue suffit (D3).
- Aucun formulaire propre à une vue : un formulaire reste déclaré par classe (D1).

## Decisions

### D1. Format 0.7 de `app.json` (`ortelia-config`, module `app`)

**La vue n'est que le conteneur de son widget.** Le widget porte toutes ses clés : ses données, ses canaux et, pour un formulaire, sa classe. C'est lui qui envoie et reçoit, et non la vue. Une table placée un jour dans un formulaire, pour une référence multiple, aura ainsi ses données et ses canaux comme celle d'une vue, sans changement de principe.

```rust
/// A channel of events between widgets: a widget sends on it, others receive it.
pub struct ChannelDef { pub id: String }

pub struct AppFile {
    // ...
    /// The channels of the application; a widget names them by `send` and `receive`.
    #[serde(default)]
    pub channels: Vec<ChannelDef>,
    // ...
}

/// A view: a place in the window that holds a widget.
pub struct ViewDef {
    pub id: String,
    pub widget: Widget,
}

pub struct TableWidget {
    /// The data shown: `/r1/…/rn`, containment references from the root, the last one a list.
    pub data: String,
    /// The channel on which the table sends its selection.
    #[serde(default)]
    pub send: Option<String>,
    /// The channels whose selections the table receives, sent by other widgets.
    #[serde(default)]
    pub receive: Vec<String>,
}

pub struct FormWidget {
    /// The class whose form is shown; without it, the form of the class of the object shown.
    #[serde(default)]
    pub class: Option<String>,
    /// The channels whose events the form receives: it shows the selected object, if only one.
    #[serde(default)]
    pub receive: Vec<String>,
}
// `EmptyWidget` stays without field.
```

**Le format dit déjà ce que chaque widget accepte.** Les trois structures ont `deny_unknown_fields`. serde refuse donc, avec une erreur qui cite la clé :
- un `send` dans un formulaire ;
- un `data` dans une vue vide ;
- un `data` ou un `send` posé sur la vue, comme au format 0.6.

`data` est obligatoire pour une table. Les erreurs `MissingData` et `UnexpectedData` disparaissent de `ConfigError`, avec leurs cas dans `check_view`. Le schéma généré décrit les mêmes règles, et l'éditeur les signale pendant la saisie. En Java, ce serait passer d'une validation à la main d'une `Map` à une classe par widget, dont le lecteur refuse les champs inconnus.

`Widget` gagne deux accesseurs, pour que la vérification et le broker n'aient pas à connaître chaque widget :

```rust
impl Widget {
    /// The channel on which the widget sends, if any: only a table sends.
    pub fn send(&self) -> Option<&str> { ... }
    /// The channels the widget receives: none for an empty view.
    pub fn receive(&self) -> &[String] { ... }
}
```

**Les formulaires restent déclarés par classe**, dans `presentations`, et toutes les vues qui montrent le formulaire d'une classe le partagent. Quand un widget de champ aura des données ou des canaux, il les aura donc dans le formulaire de la classe, les mêmes pour toutes ces vues. Son chemin de données partira de l'objet montré, et non de la racine. Les deux sont hors périmètre.

Tout reste descriptible par le métamodèle. `channels` est une contenance multiple d'objets `Channel`. `send` est une référence simple vers un `Channel`, désigné par son nom (`refersTo`), et `receive` une référence multiple. `class` est une référence facultative vers une classe. C'est pourquoi `class` absente veut dire « toute classe », plutôt qu'une valeur `"*"` qui ne serait le nom d'aucune classe.

`APP_FORMAT_VERSION` passe à `0.7`. Les commentaires `///` deviennent les descriptions du schéma (`CLAUDE.md`).

L'annuaire :

```json
"channels": [ { "id": "personne" } ],
...
{ "_type_": "View", "id": "personnes",
  "widget": { "_type_": "Table", "data": "/annuaire/personnes", "send": "personne" } },
{ "_type_": "View", "id": "proprietes",
  "widget": { "_type_": "Form", "class": "Personne", "receive": [ "personne" ] } }
```

### D2. Vérification des canaux (`ortelia-config`, module `check`)

**Un widget est désigné par sa vue.** Dans ce changement, seul le widget d'une vue envoie ou reçoit, et une vue n'a qu'un widget : l'identifiant de la vue suffit. Quand un widget de champ enverra ou recevra, son adresse s'allongera du chemin du champ dans le formulaire. Le broker changera alors de type d'adresse, mais pas de principe.

**Le résultat est une table de routage**, et non des champs ajoutés à chaque variante de `CheckedView` :

```rust
pub struct CheckedChannel {
    pub id: String,
    /// The widgets that send on it, by the id of their view, in the order of the window
    /// (depth first).
    pub senders: Vec<String>,
    /// The widgets that receive it, likewise.
    pub receivers: Vec<String>,
}
// CheckedApp::channels: Vec<CheckedChannel>, in the order of `channels`.
```

C'est tout ce dont le broker a besoin (D3). `CheckedView` et ses trois variantes restent inchangées. Le test du scénario « Canaux lus » regarde cette table.

**La vérification** :
- `check_window` parcourt déjà les vues, et `check_view` reçoit en plus un accumulateur des canaux. Pour le widget de chaque vue, il lit `send()` et `receive()` (D1). Il vérifie que chaque nom désigne un canal déclaré, et qu'aucun canal ne figure deux fois dans `receive`. Ce que chaque widget accepte n'est plus à vérifier ici : serde l'a fait (D1).
- Nouvelles erreurs :
  - `DuplicateChannel { channel }` ;
  - `UnknownChannel { view, channel }` ;
  - `DuplicateReceive { view, channel }`.
- Nouveaux avertissements :
  - `ChannelWithoutSender { channel }` : le canal est reçu, mais aucun widget n'y envoie ;
  - `UnusedChannel { channel }` : le canal n'est ni envoyé ni reçu.

  Ils passent par `CheckedApp::warnings`, comme `UnknownLabelKey`, jusqu'à la barre des avertissements et au journal.
- Une classe absente du widget `Form` donne `CheckedView::Form { id, class: None }`.
- `check_table_data` lit le chemin dans `TableWidget::data`, et non plus dans la vue. Ses erreurs citent toujours la vue.

Les identifiants des canaux ont leur propre espace de noms. Un canal `personne` et une vue `personnes` ne se gênent pas, et rien n'interdit le même nom : un canal n'est jamais cherché parmi les vues.

### D3. Le broker (`ortelia-presentation`, nouveau module `broker`)

```rust
/// What an event says. Only `Select` for now; `CenterOn` and `ZoomTo` will come with the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind { Select }

/// An event between widgets: its kind and the objects it is about, without duplicate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub kind: EventKind,
    pub objects: Vec<ObjectId>,
}

/// The routes of the events: for each channel, the widgets that send on it and those that
/// receive it, by the id of their view. Built once, at the opening, from `CheckedApp::channels`.
pub(crate) struct Broker { channels: Vec<CheckedChannel> }
```

**Un événement est une donnée, pas un appel.** La source n'est pas dans l'`Event`, elle est donnée au routage. Un widget qui reçoit n'a pas à savoir qui envoie : c'est la règle « aucun lien direct entre widgets ».

**Le routage est une fonction de la présentation**, appelée par `AppState` :

```rust
/// Delivers `event`, sent by the widget of the view `source`, to the widgets that receive
/// its channel.
pub(crate) fn publish(layout: &mut LayoutNode, broker: &Broker, store: &Store,
                      source: Option<&str>, event: &Event) { ... }
```

- Le canal est celui sur lequel envoie le widget de `source`. S'il n'y en a pas, l'événement s'arrête là : c'est un « widget sans canal ».
- Chaque récepteur, hors `source`, reçoit l'événement par `ViewNode::receive(event, store)`, dans l'ordre de la fenêtre. La vue le passe à son widget, la table ou le formulaire, sans rien y ajouter.
- `receive` ne rend rien : un widget qui reçoit ne peut pas renvoyer (« Pas de renvoi »). Il n'y a donc ni boucle, ni drapeau « notifications suspendues ».
- Les tests passent `source: None` et nomment un canal, par une variante `pub(crate)`, pour livrer des événements qu'aucun widget ne produit (l'objet `Annuaire`).

**Aucun observateur.** C'est la présentation qui livre, pendant `dispatch` ou `prepare`. En Java, ce serait un bus d'événements synchrone dont la liste d'abonnés vient de la configuration, et non d'appels à `addListener` : la présentation possède toutes les vues, et les trouve par leur identifiant (`LayoutNode::view_mut`).

**Le journal** reçoit, au niveau `DEBUG`, une ligne par événement envoyé : canal, vue source, type et nombre d'objets. Les identifiants d'objets n'y figurent pas, et aucune valeur de donnée non plus (`CLAUDE.md`, confidentialité).

**L'emprunt.** `OpenedApp` gagne le champ `broker`. Pour router, `AppState` emprunte trois champs à la fois : le Document en lecture (`context`), la disposition en écriture (`layout`) et le broker en lecture (`broker`). C'est permis parce que ce sont des champs distincts, empruntés par une déstructuration : `let OpenedApp { context, layout, broker } = app;`. En C++, ce serait trois références sur trois membres ; Rust vérifie seulement qu'aucun n'est emprunté deux fois en écriture.

### D4. La sélection de la table (`ortelia-presentation`, module `table`)

**L'état**, dans `TableView` :

```rust
/// The objects selected, shown or hidden by the filter. A `HashSet`, like a
/// `java.util.HashSet`: "is this row selected?" in constant time, for each visible row.
selected: HashSet<ObjectId>,
/// The object of the last click (the start of a Shift+click range).
anchor: Option<ObjectId>,
/// The current row, moved by the arrows.
cursor: Option<ObjectId>,
/// Incremented when an arrow moves the cursor: the interface scrolls to it once.
cursor_moves: u64,
```

**Des objets, pas des positions.** La sélection suit donc le tri sans calcul, et le choix (b) du filtre (un objet caché reste sélectionné) ne coûte rien : le surlignage ne regarde que les lignes affichées.

**Les intentions** (`TableIntent`) :
- `ClickRow { row, toggle, range }` : `toggle` pour Ctrl, `range` pour Maj ;
- `SelectNext` et `SelectPrevious`, pour les flèches.

La ligne est une position dans les lignes affichées de cette image. Entre le dessin et `dispatch`, rien ne recalcule les lignes : la position désigne bien la ligne que l'utilisateur a vue.

L'esquisse de `architecture-couches.md` (`Select { view, objects }`) faisait calculer la sélection par l'interface. Ici, l'interface ne transmet que le geste. L'ancre, la plage et le basculement restent dans la présentation, qui les teste sans fenêtre.

**Les règles** (`table-view`) :
- **clic** : `selected = {o}`, et `anchor = cursor = o` ;
- **Ctrl+clic** : bascule `o`, et `anchor = cursor = o` ;
- **Maj+clic** :
  - les lignes affichées entre la position de `anchor` et `row` ;
  - `cursor = o`, `anchor` inchangée ;
  - si `anchor` n'est pas affichée, comme un clic ;
- **flèches** :
  - la ligne affichée suivante ou précédente de `cursor`, ou la première ligne sans `cursor` affiché ;
  - `selected = {o}`, `anchor = cursor = o`, et `cursor_moves += 1` ;
- **réception** :
  - `selected` = les objets reçus qui sont dans la liste de la table ;
  - `anchor = cursor` = le premier d'entre eux, et `cursor_moves` inchangé, donc pas de défilement.

Retrouver la position de `anchor` ou de `cursor` parcourt les lignes affichées. C'est en O(n), mais une fois par geste, et non à chaque image : moins d'une milliseconde sur 100 000 lignes.

**« Dans la liste de la table »** se vérifie sans parcourir la liste : l'objet est vivant, et son conteneur est l'objet parent de la liste, par la dernière référence de `data` (`Store::container`). `prepare` garde ce parent quand il recalcule `base`. C'est en O(1) par objet reçu, même pour une liste de 100 000 objets.

**Les retraits** : quand la révision change, `prepare` garde dans `selected` les seuls objets encore dans la liste, et oublie `anchor` et `cursor` s'ils n'y sont plus. Le coût est en O(k) pour k objets sélectionnés.

**L'événement envoyé** : `apply` et `prepare` rendent `Option<Event>`, avec `Some` quand `selected` a changé. Les objets y sont dans l'ordre de `base`, celui de la liste du document. Ce sont eux que l'on parcourt, en O(n) par changement.
- Cet ordre ne dépend ni du tri ni du filtre : deux vues qui ont trié différemment reçoivent le même événement.
- `apply` ne sait pas si la table a un canal d'envoi : c'est le broker qui décide qui entend (D3).

**`prepare` d'abord, livraison ensuite.** `AppState::prepare` prépare toutes les tables, en gardant les événements des retraits, puis les livre. Une table qui reçoit a donc déjà sa liste à jour, et son filtrage par « dans la liste » se fait sur la nouvelle révision. Le borrow checker l'impose de toute façon : la boucle sur `views_mut()` tient déjà toutes les vues en écriture.

**La lecture par l'interface** (`TableRef`) :
- `is_selected(row) -> bool` : une recherche dans le `HashSet` ;
- `cursor_moves() -> u64` et `cursor_row() -> Option<usize>`, une position que l'interface ne demande que quand `cursor_moves` a changé.

C'est le même principe que le numéro `layout` des colonnes : un compteur dit à l'interface qu'il y a quelque chose à faire une fois.

### D5. Le formulaire (`ortelia-presentation`, module `form`)

```rust
pub struct FormView {
    id: String,
    /// The class declared by the view; `None`: the class of the object shown.
    class: Option<ClassId>,
    /// The form of `class`, or else one per concrete class of the model, in the model order.
    forms: Vec<(ClassId, FormGrid)>,
    object: Option<ObjectId>,
}
```

**Les formulaires sont construits à l'ouverture.** Pour une vue sans classe, `FormView::new` construit le formulaire de chaque classe concrète, par la règle actuelle : présentation la plus proche, sinon formulaire déduit. Les libellés manquants sont donc comptés à l'ouverture, comme ailleurs (`form-view`, « Libellés des formulaires de toute classe »).
- **L'autre solution**, construire à la première réception d'un objet de la classe, ferait apparaître des avertissements en cours de session. Elle demanderait aussi une `LabelLookup` hors de l'ouverture.
- **Le coût** : un formulaire par classe concrète, quelques dizaines dans un modèle réel ; c'est négligeable.
- **La recherche** : le formulaire d'un objet se trouve par une recherche linéaire sur sa classe exacte, à chaque image. Les objets sont toujours d'une classe concrète.

**La réception** : `receive(event)` garde `objects[0]` s'il n'y a qu'un objet, et `None` sinon. `FormView::read` garde ses vérifications : objet vivant et, pour une vue avec classe, de cette classe ou d'une sous-classe.

**La lecture par l'interface** : `FormRef::form()` rend `Option<&FormGrid>`. C'est `None` pour une vue sans classe qui ne montre aucun objet : l'interface ne dessine rien. Une vue avec classe a toujours son formulaire, vide sans objet.

`AppState::set_form_object` disparaît. Les tests de la présentation passent par le broker, avec une source `None`. Ceux de l'interface et la capture cliquent sur une ligne, ou envoient l'intention de ce clic.

### D6. Dessin et clavier (`ortelia-ui-egui`, module `table`)

- **Lignes cliquables** : `TableBuilder::sense(Sense::click())`.
  - Pour chaque ligne visible, `row.set_selected(table.is_selected(index))` avant ses cellules.
  - Après ses cellules, `row.response().clicked()` donne l'intention `ClickRow`, avec `modifiers.command` (Ctrl sous Windows et Linux) pour `toggle` et `modifiers.shift` pour `range`.
  - Ces intentions rejoignent celles du corps de la table, après les redimensionnements.
- **Les cellules ne doivent pas capter le clic.** Les textes passent en `Label::selectable(false)` : un label sélectionnable sent les clics et les glissés, pour la sélection du texte, et prendrait le clic à la ligne. La case désactivée ne réagit pas.
- **Le focus** :
  - chaque table enregistre, à chaque image, une zone focalisable qui ne sent pas les clics, `ui.interact(rect, focus_id, Sense::focusable_noninteractive())` sur le rectangle de la table. Sans cela, egui retirerait le focus à la fin de l'image ;
  - un clic sur une ligne lui donne le focus (`request_focus`) ;
  - tant qu'elle l'a, `set_focus_lock_filter(focus_id, EventFilter { vertical_arrows: true, .. })` garde les flèches pour elle, et `key_pressed(ArrowDown / ArrowUp)` donne `SelectNext` / `SelectPrevious` ;
  - dans le champ de filtre, le `TextEdit` a le focus et garde les flèches : la table ne les voit pas.
- **Le défilement** : l'interface garde dans les données temporaires d'egui la dernière valeur de `cursor_moves` qu'elle a vue, comme pour `layout`. Quand elle change, elle appelle `TableBuilder::scroll_to_row(cursor_row, None)`, qui défile juste assez.
- **Le formulaire** : `form::draw_form_view` ne dessine rien quand `FormRef::form()` vaut `None`.

### D7. Tests, par niveau

| Niveau | Ce qui est vérifié |
|---|---|
| 1. `ortelia-config` | un test par erreur et par avertissement des canaux ; clés refusées dans un widget ou sur la vue ; `data` dans le widget ; classe facultative ; table de routage ; version 0.7 |
| 1. `ortelia-presentation` | règles de la sélection (clic, Ctrl, Maj, flèches, tri, filtre, retraits, réception) ; événements envoyés et leur ordre ; routage (deux couples maître-détail, émetteur exclu, pas de renvoi ni de relais, plusieurs canaux) ; formulaire sans classe ; sélection hors de l'état de session |
| 2. egui_kittest | intentions des clics (avec Ctrl et Maj) et des flèches, focus après un clic, flèches dans le filtre, défilement par les flèches et pas de défilement à la réception, maître-détail de l'annuaire de bout en bout |
| 3. Captures | `form` renouvelée : ligne de `Dupont` surlignée ; `main_window` inchangée, rien n'étant sélectionné au lancement |

Pour les scénarios « Émetteur exclu » et « Pas de renvoi », les vues comptent, dans les tests seulement (`#[cfg(test)]`), les événements qu'elles reçoivent. La table compte déjà de la même façon les calculs de ses lignes (`row_computations`).

## Risks / Trade-offs

- [Un label de cellule capte le clic, et la ligne ne voit rien] → `selectable(false)` ; le test du maître-détail de bout en bout clique sur la cellule `Dupont`.
- [egui retire le focus de la table, ou passe les flèches au widget voisin] → une zone focalisable enregistrée à chaque image, et le filtre de focus. Les tests « Focus après un clic » et « Flèches dans le filtre » le vérifient.
- [Un objet sélectionné caché par le filtre passe inaperçu, et une future action le toucherait] → choix (b) du porteur du projet. Quand viendront les actions, il faudra revoir ce point, par exemple en montrant le nombre d'objets sélectionnés près du compteur.
- [Les formulaires d'une vue sans classe sont construits pour des classes qui ne seront jamais montrées, et leurs libellés manquants deviennent des avertissements] → c'est le prix d'avertissements tous donnés au lancement. Une vue sans classe vise l'application 2, où presque toutes les classes se montrent.
- [Les parcours en O(n) de la sélection, sur 100 000 lignes : plage, flèches, objets de l'événement] → une fois par geste, et non à chaque image : moins d'une milliseconde. Aucune mesure n'est ajoutée à `table-bench`.
- [Le format 0.7 refuse les fichiers 0.6] → comme à chaque version (D1). L'annuaire et les applications de test sont mis à jour dans le même changement.
- [Les erreurs sur `data`, `send` et `receive` mal placés viennent de serde : elles citent la clé, la ligne et la colonne, mais plus le nom de la vue] → c'est le comportement de toute clé inconnue ou manquante. serde lit d'abord tout le widget, parce que `_type_` peut venir après les autres clés : la position citée est donc vers la fin de l'objet du widget. La tâche 1.1 le vérifie. Le schéma signale aussi ces clés dans l'éditeur.

## Migration Plan

- `examples/annuaire/app.json` passe au format 0.7 : `data` dans le widget de la table, et le canal (D1).
- Les textes `app.json` des tests passent au format 0.7, avec `data` dans le widget.
- `schemas/app.schema.json` est régénéré par `cargo xtask gen-schemas`.
- La référence `form` est régénérée dans WSL2 (`UPDATE_SNAPSHOTS=1`), puis regardée avant d'être versionnée.
- Le format de l'état de session est inchangé : les fichiers `app.session.json` existants restent valides.

## Open Questions

- Montrer le nombre d'objets sélectionnés (« 2 sélectionnés ») près du compteur des lignes ? Ce serait utile avec le choix (b), et indispensable avec les actions. Cela ne change ni les spécifications ni les tâches de ce changement.
