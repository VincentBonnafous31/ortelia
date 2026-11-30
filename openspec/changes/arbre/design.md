# Conception : arbre

## Context

Voir `proposal.md` pour la motivation, et les spécifications `tree-view` et `object-labels` pour le comportement attendu.

État actuel, qui contraint la conception :
- **Présentation par classe** (`ortelia-config`, `CheckedPresentation`) : une table et un formulaire, cherchés par `nearest_presentation` (`ortelia-presentation`, `lib.rs`), qui prend la présentation entière de la classe la plus proche, puis sa section.
- **Table** (`ortelia-presentation`, `table.rs`) : la sélection (`selected`, `anchor`, `cursor`, `cursor_moves`) et ses règles (`click`, `step`, `select`) ne dépendent que de deux opérations sur les lignes affichées, `object_at(row)` et `row_of(obj)`. Les cellules sont calculées à la demande, pour les lignes visibles (`TableRef::cell`).
- **Dessin de la table** (`ortelia-ui-egui`, `table.rs`) : `egui_extras::TableBuilder` avec `sense(Sense::click())`, `body.rows(..)` (lignes virtuelles), `row.set_selected(..)`, une zone de focus enregistrée à chaque image, `Memory::set_focus_lock_filter` pour garder les flèches verticales, et `scroll_to_row` quand le compteur `cursor_moves` change.
- **Libellés** (`ortelia-presentation`, `labels.rs`) : `LabelLookup` cherche les libellés dans la langue courante et rassemble les clés manquantes pendant la construction des vues ; `relabel` refait ce travail au changement de langue.
- **Store** (`ortelia-model`) : `Store::container(obj)` rend le parent et la référence d'un objet, `Store::children(obj, ref)` les objets d'une référence ; `Class::references()` donne toutes les références de contenance, celles des classes mères d'abord.
- Le futur TreeTable (arbre à colonnes) est hors périmètre, mais l'arbre doit pouvoir le devenir sans être réécrit.

## Goals / Non-Goals

**Goals :**
- Un arbre qui tient 100 000 nœuds sous un même parent : rien de proportionnel au nombre de nœuds n'est fait à chaque image.
- Une seule logique de sélection pour la table et l'arbre.
- Un dessin et un view-model que le TreeTable n'aura qu'à compléter de colonnes.
- Le libellé d'un objet calculé par une règle préparée une fois par classe, réutilisable ailleurs plus tard.

**Non-Goals :**
- Les rôles d'accessibilité propres aux nœuds (`TreeItem`, état déplié) : l'arbre est un nœud de rôle `Tree`, ses lignes des libellés (voir les questions ouvertes).
- Le partage des libellés d'objets entre plusieurs vues : chaque arbre a les siens (quelques classes, quelques chaînes).

## Decisions

### D1. Format de `app.json` 0.9 (`ortelia-config`)

- `PresentationDef` gagne `label: Option<LabelDef>` (`LabelDef { path }`) et `tree: Option<TreeDef>` (`TreeDef { children: Vec<TreeChildDef> }`, `TreeChildDef { reference }`).
- `Widget` gagne la variante `Tree(TreeWidget)` : `data`, `expand_levels: Option<u32>` (`expandLevels`), `send`, `receive`. `Widget::send` et `Widget::receive` couvrent la nouvelle variante : le routage des canaux (`broker-selection`) ne change pas.
- Vérifiés : `CheckedPresentation` gagne `label: Option<AttrId>` et `tree: Option<Vec<RefId>>` ; `CheckedView` gagne `Tree(CheckedTreeView)`, avec l'identifiant, le chemin résolu (`Vec<RefId>`, vide pour `/`), la classe de départ (le type déclaré de la dernière référence, ou la racine), `expand_levels` (1 par défaut) et les canaux.
- Nouvelles erreurs de `ConfigError`, chacune avec son bras dans `user_message()`, son exemple dans `message::samples()` et son message dans `config.ftl` en français et en anglais : attribut de libellé inconnu, attribut de libellé booléen, enfant inconnu, enfant en double, départ d'un arbre sur une liste, `expandLevels` hors bornes. Un segment inconnu du chemin d'un arbre reprend `UnknownDataSegment`.
- `APP_FORMAT_VERSION` passe à `0.9`, et `cargo xtask gen-schemas` régénère `schemas/app.schema.json`.

**Pourquoi des enfants objets** (`{ "reference": "personnes" }`) plutôt qu'une liste de noms : chaque enfant pourra recevoir des options (nœud intermédiaire « Personnes (10) », tri, filtre par classe) sans changer de format, et le format reste descriptible par le métamodèle : une contenance d'objets qui ont une référence par nom.

**Pourquoi `label` hors de `tree`** : le libellé d'un objet n'est pas propre à l'arbre (listes de références, titres plus tard).

### D2. Libellé d'un objet : une règle par classe (`ortelia-presentation`, module `object_label`)

`ObjectLabels` tient, pour chaque classe concrète qu'un arbre peut montrer, une règle préparée :

```rust
enum LabelRule {
    /// The value of `attr`, formatted as a cell; `class_label` when it has no value.
    Attribute { attr: AttrId, format: ValueFormat, class_label: String },
    /// The label of the class.
    Class(String),
}
```

- **Construction** : pour chaque classe, `nearest_presentation` donne la présentation qui vaut, puis son `label`. Le libellé de la classe vient de `LabelLookup::key(nom de la classe)`, et les littéraux d'un énuméré de `LabelLookup::literals`. Les clés manquantes sont ainsi rassemblées par le mécanisme existant : c'est ce qui donne les avertissements de `labels` (« Libellés manquants d'un arbre ») sans code à part. `relabel` reconstruit les règles dans la nouvelle langue.
- **Texte d'un objet** : `ObjectLabels::text(store, obj)` lit la classe de l'objet, sa règle (un `Vec` indexé par la classe), puis la valeur de l'attribut, mise en forme par `ValueFormat::text(value, false)`. Pour un nœud visible, c'est une lecture et une mise en forme, sans recherche de libellé.
- C'est l'équivalent d'une `Map<EClass, ILabelProvider>` préparée une fois, comme un `AdapterFactoryLabelProvider` dont les fournisseurs seraient calculés à l'ouverture.

**Classes qu'un arbre peut montrer** : la fermeture, depuis la classe de départ, par les enfants de chaque classe (déclarés ou déduits), en prenant pour chaque référence son type déclaré et toutes ses sous-classes concrètes. Le calcul se fait sur le modèle, à la construction, et ne dépend pas des données.

### D3. Structure de l'arbre (`ortelia-presentation`, module `tree`)

```rust
pub struct TreeView {
    id: String,
    data: Vec<RefId>,                  // from the root to the start object
    children: Vec<Option<Vec<RefId>>>, // per class: the child references (declared or deduced)
    labels: ObjectLabels,
    expand_levels: u32,
    expanded: HashSet<ObjectId>,
    selection: RowSelection,           // D4
    // --- Index ---
    rows: Vec<TreeRow>,                // the visible rows, depth first
    key: Option<(u64, u64)>,           // (revision, expansions) the rows were computed for
    expansions: u64,                   // incremented at each fold or unfold
    initialized: bool,                 // the first levels unfolded
}

struct TreeRow { obj: ObjectId, depth: u32, expandable: bool }
```

- **Les enfants par classe** sont préparés une fois (`Vec` indexé par `ClassId`) : ceux du `tree` de la présentation qui vaut, sinon `Class::references()`.
- **Lignes visibles** : un parcours en profondeur des seuls nœuds dépliés, avec une pile explicite et non une fonction récursive. Un modèle peut être profond (le Store admet 100 000 générations), et la pile d'appels de Rust, comme celle de C++, ne grandit pas à la demande. Pour chaque ligne, `expandable` vaut vrai si l'une des références d'enfants n'est pas vide : quelques lectures par ligne. Les libellés ne sont pas calculés ici.
- **Recalcul** : `prepare(document)` recalcule les lignes si la révision du document ou le compteur `expansions` a changé, comme la table avec ses index. Après un changement de révision, il retire de `expanded` et de la sélection les objets morts (`Store::is_alive`), et rend l'événement de la nouvelle sélection si elle a changé.
- **Dépliés à l'ouverture** : à la première préparation, `initialized` faux, les nœuds de profondeur inférieure à `expand_levels` sont dépliés par un parcours limité à ces niveaux.
- **Lecture par l'interface** : `TreeRef`, comme `TableRef`, donne `row_count()`, et pour une ligne `depth`, `expandable`, `expanded`, `is_selected` et `label` (calculé à cet appel), ainsi que `cursor_moves()` et `cursor_row()`. Le TreeTable y ajoutera `cell(row, column)`, calculée de la même façon.
- **Intentions** (`TreeIntent`) : `ClickRow { row, toggle, range }`, `Toggle { row }`, `SelectNext`, `SelectPrevious`, `CollapseOrParent` (flèche gauche), `ExpandOrFirstChild` (flèche droite). Elles passent par `Intent::Tree { view, intent }`, routée vers la seule vue `view`, comme `Intent::Table`.
- **Replier** : si la ligne courante est cachée par le nœud replié (un de ses ancêtres est ce nœud, d'après `Store::container`), le nœud devient la ligne courante. Aucun événement n'est rendu.
- **Ordre de l'événement** : une sélection d'un seul objet est envoyée telle quelle. Pour plusieurs objets, un parcours en profondeur de tout l'arbre, dépliés ou non, les donne dans l'ordre de l'arbre, une fois par changement : c'est O(n), comme le parcours de la liste que fait la table.
- **Réception** : un objet est gardé s'il remonte jusqu'à l'objet de départ par `Store::container`, chaque pas passant par une référence d'enfants de la classe du parent. C'est O(profondeur) par objet. Aucun nœud n'est déplié et le compteur de défilement ne change pas.

**Alternative écartée** : un arbre de nœuds en mémoire (un nœud par objet, avec ses enfants), à la manière d'un `TreeViewer` qui crée ses `TreeItem`. Il faut alors le tenir à jour à chaque transaction, et il prend de la place pour tous les objets, même repliés. La liste des lignes visibles, recalculée à la révision, suffit, et ne coûte que les lignes dépliées.

### D4. Sélection partagée (`ortelia-presentation`, module `selection`)

`RowSelection` reprend les champs et les règles de la table : `selected: HashSet<ObjectId>`, `anchor`, `cursor`, `cursor_moves`, et les méthodes `click`, `step`, `replace` (réception), `retain_alive`. Les lignes affichées lui sont données par un trait :

```rust
pub(crate) trait VisibleRows {
    fn object_at(&self, row: usize) -> Option<ObjectId>;
    fn row_of(&self, obj: ObjectId) -> Option<usize>;
}
```

La table et l'arbre l'implémentent sur leurs index. `RowSelection` reçoit un `&dyn VisibleRows`, comme une interface Java passée en paramètre : pas de paramètre générique, une seule version compilée. L'événement reste construit par chaque widget, puisque l'ordre diffère (ordre de la liste pour la table, ordre de l'arbre pour l'arbre).

**Pourquoi d'abord extraire, puis s'en servir** : la table a tous ses tests de sélection (`table/selection_tests.rs`). Les déplacer sans changer de comportement, tests au vert, avant d'écrire l'arbre, garantit que la table ne change pas.

### D5. Dessin : une table d'une colonne (`ortelia-ui-egui`, module `tree`)

- `TableBuilder` à une colonne (`Column::remainder()`), `sense(Sense::click())`, `body.rows(ROW_HEIGHT, row_count, ..)` : seules les lignes à l'écran sont demandées à la présentation, comme pour la table.
- Dans la cellule : un retrait de `depth × INDENT` points, puis, pour un nœud dépliable, un petit bouton `⏷` (déplié) ou `⏵` (replié), nommé pour l'accessibilité par `Response::accessible_name` (`Replier`, `Déplier`), sinon un espace de la même largeur, puis le libellé, un `Label::selectable(false)`. Les deux glyphes sont dans les polices d'egui (déjà utilisés par le tri et le calendrier).
- **Clic** : un bouton garde son clic pour lui, et la ligne ne le voit pas, comme un label sélectionnable. Le triangle émet donc `Toggle` sans sélection. Un clic sur la ligne émet `ClickRow` avec Ctrl et Maj, et un double-clic (`Response::double_clicked`) émet `Toggle`.
- **Clavier et défilement** : la zone de focus, la demande de focus au clic, `set_focus_lock_filter` et `scroll_to_row` sur changement de `cursor_moves` sont sortis de `table.rs` dans un module commun (`rows`), utilisé par la table et l'arbre. L'arbre garde aussi les flèches horizontales (`EventFilter { horizontal_arrows: true, vertical_arrows: true, .. }`).
- **Accessibilité et tests** : l'arbre est dessiné dans un `ui.scope_builder(UiBuilder::new().accessibility_role(Role::Tree), ..)`, comme le formulaire avec `Role::Form`. Les tests y cherchent ses lignes (`get_by_role(Role::Tree).get_by_label("Dupont")`), car la table montre aussi `Dupont`.
- Versions : egui et egui_extras 0.37.0, egui_kittest 0.37.0. API vérifiée dans les sources de la 0.37.0 (Context7 ne couvre pas `TableBuilder` pour cette version) : `TableBuilder::sense`, `scroll_to_row`, `TableBody::rows`, `TableRow::set_selected`, `TableRow::response`, `Response::double_clicked`, `Response::accessible_name`, `EventFilter::horizontal_arrows`, `UiBuilder::accessibility_role`, `Role::Tree`.

**Pourquoi pas une crate d'arbre** : le TreeTable demandera des colonnes, des en-têtes, des largeurs réglables et le défilement horizontal, que la table d'egui_extras fait déjà. Un widget d'arbre sans colonnes serait à remplacer au TreeTable. Avec une table d'une colonne, le TreeTable ajoute des colonnes à la même table, et `TreeRef::cell` à la même présentation.

### D6. Place dans l'application (`ortelia-presentation`)

- `ViewContent::Tree(Box<TreeView>)` et `ViewRef::Tree(TreeRef)` ; `LayoutNode::build`, `relabel`, `ViewNode::prepare` et `ViewNode::receive` traitent la nouvelle variante, et le `match` exhaustif signale chaque oubli.
- L'état de session n'enregistre que les tables : sa construction (`lib.rs`) rend `None` pour une vue arbre, comme pour un formulaire, et une vue arbre n'y laisse rien.
- Textes d'Ortelia : `Message::TreeExpand` et `Message::TreeCollapse` (`tree-expand`, `tree-collapse`), dans les deux catalogues et dans `Message::samples`, rendus dans `UiTexts`.

### D7. Disposition de l'annuaire

Le contenu de la fenêtre devient le split horizontal `general` de poids `[20, 80]`, avec la vue `arbre` puis le split `principal` d'avant, inchangé (`[65, 35]`, table et formulaire).

**Pourquoi un split imbriqué** plutôt qu'un seul split à trois enfants : `principal` garde ses deux enfants et ses parts. Les scénarios de `window-layout` et `session-state` qui en parlent restent vrais, et un `app.session.json` existant garde ses parts ; seules changent les largeurs en points.

### D8. Mesure (`ortelia-presentation`, exemple `table-bench`)

`table-bench` ajoute une ligne : depuis l'arbre ouvert, replier l'annuaire, préparer, puis mesurer le dépliage et la préparation qui recalcule les lignes (100 000 lignes à la profondeur 2). Seuil de la spécification : 200 ms ; une centaine de milliers d'ajouts dans un `Vec` doit tenir en quelques millisecondes.

## Risks / Trade-offs

- [La ligne voit aussi le clic du triangle, et le sélectionne] → un test egui_kittest le vérifie (scénario « Clic sur le triangle de l'annuaire ») ; sinon, l'interface ne retient pas le clic de la ligne quand le triangle a été cliqué dans la même image.
- [Les tests existants cherchent `Dupont` par son libellé, et le trouvent maintenant deux fois] → les cellules de la table portent leur texte en valeur et non en libellé, et les tests de l'arbre cherchent sous le nœud de rôle `Tree` ; les tests ambigus sont limités à leur vue.
- [Les tests de disposition et de session qui comptent en points changent] → les nouvelles largeurs sont dans les scénarios modifiés (`window-layout`, `session-state`) ; la séparation est glissée de 80 points pour garder la part 0,55.
- [Les captures à 640 × 400 réservent 128 points à l'arbre, et le formulaire est plus étroit] → les captures sont renouvelées et regardées avant d'être versionnées ; le test de capture peut placer les séparations s'il le faut.
- [Maj+clic et réception cherchent une ligne par un parcours des lignes] → O(lignes) par clic, comme la table, sans coût par image.
- [Le libellé `nom` ne distingue pas deux homonymes] → accepté pour cet incrément ; un gabarit ou une expression viendra plus tard.
- [Un nœud déplié qui perd tous ses enfants reste dans `expanded`] → sans effet visible (il est montré comme une feuille), et ses enfants réapparaissent dépliés.

## Migration Plan

- Format 0.9 sans migration, comme à chaque version : `examples/annuaire/app.json` et tous les textes `app.json` des tests passent en 0.9. Les applications générées par `gen-data` recopient `app.json` et suivent.
- L'ébauche de `examples/annuaire/annuaire.model.json` (`Annuaire.nom`) est retirée : le modèle revient à son état d'avant.
- Un `app.session.json` existant reste lisible : `principal` garde ses parts, et `general` prend celles de `app.json`.

## Open Questions

- Rôles `TreeItem` et état déplié dans l'arbre d'accessibilité, pour les lecteurs d'écran : ajoutables plus tard sans changer les spécifications.
- Largeur du retrait (`INDENT`) et défilement horizontal d'un arbre profond : réglés au dessin, au vu des captures.
- Libellés d'objets partagés par toute l'application quand d'autres widgets s'en serviront (listes de références de l'application 2).
