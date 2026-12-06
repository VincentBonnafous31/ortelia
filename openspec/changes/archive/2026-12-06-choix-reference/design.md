# Conception : choix d'une référence

## Context

Voir `proposal.md` (Why). État actuel, issu de `references-non-contenantes` :

- **Store** (`ortelia-model`) : une référence non contenante simple occupe un emplacement qui vaut `NoLink`, `Link(ObjectId)` ou `Unresolved(StrRef)` ; une liste, `Links(Option<u32>)`. Le Store sait lire un lien (`link`, `links`, `has_links`) et en écrire à la lecture (`add_link_to`, `add_unresolved`, `pub(crate)`). Il ne sait pas encore changer un lien en cours de session.
- **Document** (`ortelia-model`) : le journal (`Change`) connaît `Set`, `Created`, `Deleted` et `Replaced`. Le seul `match` exhaustif sur `Change` hors du modèle est `touches` (`ortelia-service/src/app.rs`), qui déduit les sources modifiées.
- **Configuration** (`ortelia-config/src/form.rs`) : un champ dont le `path` désigne une référence non contenante (`Shown::Link`) a `TextField` par défaut. Tout autre widget déclaré donne `ConfigError::WidgetMismatch`, qui nomme la classe cible.
- **Présentation** (`ortelia-presentation/src/form.rs`) :
  - le champ d'une référence est `FormCell::Link(LinkCell)`, un texte toujours désactivé (`link_text`), hors de la copie de travail ;
  - la copie de travail est `edits: Vec<(AttrId, OwnedValue)>` ;
  - le libellé et l'icône d'un objet (`ObjectLabels`, `ObjectIcons`) ne sont préparés que pour le bandeau (`BannerRules`), et seulement s'il n'est pas retiré (`"banner": false`).
- **Interface** (`ortelia-ui-egui/src/form.rs`) : la `ComboBox` d'un énuméré dessine une entrée vide nommée pour l'accessibilité (`no_value`) puis les littéraux (`selectable_label`).

## Goals / Non-Goals

**Goals :**
- Un changement de lien qui passe, comme toute modification, par une transaction du Document et son journal.
- Des candidats calculés par la présentation, testés sans interface ; l'interface ne fait que dessiner la liste et émettre une intention.
- Aucun coût pour une application dont le formulaire n'a pas de liste de références (l'annuaire).

**Non-Goals :**
- Les références multiples (liste à cocher), le filtrage des candidats, la recherche dans la liste : voir la proposition, « Hors périmètre ».
- Un cache des candidats : la liste n'est calculée que pendant qu'elle est ouverte (voir Risks).

## Decisions

### D1. Un changement de lien distinct dans le journal (`ortelia-model`)

`Change` reçoit une variante `Linked { obj, reference: RefId, old: Option<OwnedLink>, new: Option<OwnedLink> }`, avec :

```rust
pub enum OwnedLink {
    Object(ObjectId),
    /// The identifier kept by an unresolved reference.
    Unresolved(String),
}
```

`Option<OwnedLink>` vaut `None` pour une référence vide, comme `Option<T>` remplace un pointeur nul en C++. `OwnedLink` possède son texte (un `String`, et non un `&str` emprunté au Store) : le journal survit aux modifications suivantes, comme `OwnedValue` pour `Set`.

`Edit::set_link(obj, reference, target: Option<ObjectId>) -> Result<(), StoreError>` appelle `Store::set_link` (`pub(crate)`), qui :
- panique si la référence est une contenance ou une liste. C'est une erreur de programmation, comme pour `Store::links` : la configuration n'offre de liste qu'aux références simples ;
- refuse une cible supprimée par une nouvelle variante `StoreError::DeadTarget { reference }` ;
- refuse une cible d'une autre classe par `StoreError::NonConformingClass`, déjà utilisée pour la création ;
- n'enregistre rien si le lien ne change pas. Une référence non résolue vers `Inconnu` est toujours changée par un choix, même si un objet porte maintenant cet identifiant : un lien vers un objet n'est pas égal à un identifiant gardé.

`DeadTarget` est, comme les autres `StoreError`, une erreur interne (message `internal-error`, son texte anglais en détail) : elle n'est que journalisée par Appliquer. Elle a son exemple dans `message::samples()`.

*Alternative écartée* : une `Change::Set` dont la valeur serait un lien. Les attributs et les références ont des identifiants distincts (`AttrId`, `RefId`), et un lien n'est pas une valeur typée de `Value` ; les mêler obligerait chaque lecteur du journal à distinguer les deux.

### D2. Source modifiée : celle de l'objet seulement (`ortelia-service`)

Dans `touches`, `Change::Linked { obj, .. }` vaut `in_branch(store, obj, target)` pour un objet vivant. Pour un objet supprimé depuis, il vaut `false` : sa suppression, enregistrée avec son parent vivant, rend déjà sa source modifiée, comme pour `Set`. Aucun identifiant ne change, donc aucune autre source n'est touchée. L'écriture reste celle de `references-non-contenantes` (l'identifiant actuel de la cible, ou rien).

### D3. Le champ d'une référence simple, une liste (`ortelia-config`)

Dans `check_field` :
- **widget par défaut** d'une référence non contenante : `ComboBox` si elle est simple, `TextField` si elle est multiple ;
- **widgets acceptés** : `ComboBox` ou `TextField` pour une simple, `TextField` pour une multiple. Le refus garde `ConfigError::WidgetMismatch`, qui nomme la classe cible : pas de nouvelle erreur, ni de nouveau message.

Le format de `app.json` reste 0.14 : les types serde ne changent pas, donc les schémas non plus (`cargo xtask gen-schemas --check` le confirme). Un fichier valide le reste ; un champ de référence sans widget change seulement d'aspect.

### D4. La copie de travail tient aussi les liens (`ortelia-presentation`)

- **Champ** : `LinkCell` reçoit `list: bool` (le widget est `ComboBox`) et `required: bool` (`Reference::is_required`, pas d'entrée vide). Le formulaire déduit du modèle donne `ComboBox` à une référence simple, comme la configuration (D3).
- **Copie** : `FormView` reçoit `link_edits: Vec<(RefId, Option<ObjectId>)>`, cherché linéairement comme `edits` (quelques champs). Un choix égal au lien du document retire l'entrée : la copie redevient celle de l'objet. Un objet choisi n'est jamais un identifiant gardé, d'où `Option<ObjectId>` et non `Option<OwnedLink>`.
- **Intention** : `FormIntent::Link { reference: RefId, target: Option<ObjectId> }`, construite par `FormRef::link_intent(cell, target)`. Dans `apply`, elle est ignorée si le champ n'est pas une liste du formulaire montré, ou si l'objet est en lecture seule, comme les intentions des champs.
- **Effets sur la copie** :
  - `modified()` tient compte de `link_edits` ;
  - `Cancel`, la réponse « Abandonner » de la boîte et le changement d'objet vident `link_edits` avec `edits` ;
  - `write` appelle `set_link` pour chaque entrée, dans la même transaction que les valeurs. Une erreur (la cible choisie a été supprimée entre-temps) est journalisée sans valeur, comme pour `set`, et le champ suivant est appliqué.
- **Vue-modèle** :
  - `FormRef::link_choice(cell) -> LinkEntry`, la valeur montrée par la liste fermée, demandée à chaque image : un lien et deux lectures (libellé, icône) ;
  - `FormRef::link_candidates(cell) -> Vec<LinkEntry>`, les entrées de la liste ouverte, demandées seulement quand egui dessine la liste ouverte (la fermeture de `ComboBox::show_ui` n'est appelée qu'alors) ;
  - `LinkEntry { target: LinkTarget, icon: Option<ObjectIcon>, text: String, selected: bool }`, où `LinkTarget` vaut `Unresolved`, `Empty` ou `Object(ObjectId)`. L'interface ne fabrique une intention que pour `Empty` et `Object`.
- **Candidats** : `store.descendants(root)`, filtré par `model.is_subclass_of(store.class_of(obj), target_class)`. C'est un parcours en profondeur des contenances, dans l'ordre des références de chaque classe, donc l'ordre de l'arbre déduit du modèle. Dans l'éditeur, le modèle (`/model`) vient avant les types de base (`/baseTypes`), selon l'ordre des références de `Workspace`.
- **Libellés et icônes** : `BannerRules` devient `ObjectNames { labels: ObjectLabels, icons: ObjectIcons }`. Il est préparé si le bandeau est montré ou si un formulaire a une liste de références, pour les classes montrées par la vue et pour les classes concrètes conformes à la cible de chaque liste. Un drapeau `banner: bool` garde le retrait du bandeau. Le changement de langue les reprépare (`relabel`), comme aujourd'hui.
- **Texte « (introuvable) »** : un message Fluent `form-unresolved-link = { $identifier } (introuvable)` (en : `{ $identifier } (not found)`), variante `Message::UnresolvedLink { identifier }` du module `texts`, dans les deux catalogues et dans `Message::samples`. Il est rendu par la présentation dans la langue courante ; l'identifiant est une donnée et n'est jamais journalisé.

*Alternative écartée* : calculer les candidats une fois par révision du Document et les garder dans `FormView`. C'est plus rapide pour une très longue liste, mais demande un cache invalidé à chaque révision et à chaque changement de langue. Rien ne l'exige dans les applications actuelles (une vingtaine de candidats dans l'éditeur).

### D5. Dessin de la liste (`ortelia-ui-egui`, egui 0.37.0)

API vérifiée dans Context7 et dans les sources d'egui 0.37.0 :
- `ComboBox::selected_text(impl IntoAtoms<'a>)` (`containers/combo_box.rs`) ;
- `Ui::selectable_label(bool, impl IntoAtoms<'a>)` (`ui.rs`).

Les deux acceptent un couple `(Image, texte)`.

- `FormCell::Link(cell)` avec `cell.list()` : `egui::ComboBox::from_id_salt(..)`, de la largeur des autres listes (`COMBO_MIN`). Sa valeur fermée est `(Image::new(uri).fit_to_exact_size(16 × 16), text)`, ou le texte seul sans icône. L'URI est celle du module `icon` (`bytes://ortelia/icon/<indice>.svg`), déjà enregistrée à la première image.
- Dans `show_ui`, une entrée par `LinkEntry` (`selectable_label(selected, (image, text))`). L'entrée vide a pour texte une espace et le nom d'accessibilité `no_value`, comme pour un énuméré. L'entrée `Unresolved` n'émet rien.
- La liste est désactivée (`add_enabled_ui`) sans objet montré ou si `!form.link_editable(cell)` (lecture seule). Elle est reliée à son libellé pour l'accessibilité comme la liste d'un énuméré (`labelled_by`).
- `cell.list()` faux : le texte désactivé actuel, inchangé.

### D6. Tests

- `ortelia-model` :
  - `set_link` : nouveau lien, lien inchangé, vidé, remplaçant un non résolu, cible d'une autre classe, cible supprimée, avec le journal de chacun ;
  - exemple de `DeadTarget`.
- `ortelia-config` : widgets acceptés et refusés (simple : `ComboBox`, `TextField` ; multiple : `ComboBox` refusé), widget par défaut.
- `ortelia-service` : source modifiée par un `set_link` (celle de l'objet seule), fichier écrit.
- `ortelia-presentation` :
  - dans `links_tests.rs`, sur l'application d'essai : candidats, entrée vide, non résolu en tête, copie, Appliquer, Annuler, lecture seule, champ multiple en texte ;
  - dans `model_editor_tests.rs`, les scénarios de l'éditeur : type de `taille`, super-classe de `Personne`, type de base de `TexteLong`, référence non résolue après suppression, enregistrement sur une copie.
- `ortelia-ui-egui` :
  - egui_kittest : la liste montre la valeur ; un clic ouvre la liste, un clic sur une entrée émet `FormIntent::Link` ; la liste est désactivée en lecture seule ;
  - captures : `model_editor`, `model_editor_light` (mises à jour) et `model_editor_reference_list` (nouvelle).

## Risks / Trade-offs

- [Liste très longue : une référence vers une classe de 100 000 objets parcourt le Document à chaque image tant que la liste est ouverte, et egui dessine toutes les entrées] → Acceptable pour les applications actuelles. Un cache par révision (D4) et une recherche dans la liste sont notés « hors périmètre » ; le seuil de 100 000 lignes de la table ne s'applique pas à ce widget.
- [Une cible choisie dans la copie est supprimée avant Appliquer] → `set_link` la refuse (`DeadTarget`). Le refus est journalisé sans valeur et la référence garde son lien. Elle ne figure plus parmi les candidats, et la liste fermée montre le lien du document dès que la copie est abandonnée.
- [Un cycle d'héritage choisi par l'utilisateur (une classe super-classe d'elle-même) rend le modèle enregistré non compilable] → Assumé : la validation de l'incrément 11 le signalera ; le fichier reste lisible par l'éditeur, qui ne compile pas les données qu'il édite.
- [Les captures de l'éditeur changent (le champ `Type` devient une liste avec icône)] → Images regardées avant d'être versionnées.

## Migration Plan

Aucune : le format de `app.json` et celui des fichiers de modèle ne changent pas. Les applications existantes gardent leur configuration ; un champ de référence simple sans widget déclaré devient une liste.
