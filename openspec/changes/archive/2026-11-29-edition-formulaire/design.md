# Conception : édition dans le formulaire

## Context

Voir `proposal.md` pour la motivation. État de départ :

- `ortelia-model` : le `Document` est seul à modifier le `Store`, par une transaction (`Document::edit`, garde `Edit`), qui inscrit au journal chaque `Change::Set` avec l'ancienne et la nouvelle valeur ; la révision augmente d'une unité par transaction qui change quelque chose. `OwnedValue` est la forme possédée d'une `Value`.
- `ortelia-presentation` : `FormView` (module `form`) tient le formulaire de sa classe (ou un par classe concrète) et l'objet montré ; `FormRef::value` relit à chaque image la valeur dans le `Store`. `TableView` recalcule ses index quand la révision change, et garde sa sélection par objet. Le broker livre un `Select` pendant l'intention qui l'a produit (`broker::publish`, `FormView::receive`). Les boîtes (`DialogViewModel`) n'ont qu'un bouton.
- `ortelia-presentation`, module `format` : `ValueFormat::text` rend une valeur selon les conventions de la langue et un motif LDML (`DatePattern`, lu par `ortelia-config`) ; noms complets et abrégés des mois et des jours (CLDR) ; `fold` (module `fold`) replie casse et accents pour le filtre.
- `ortelia-ui-egui`, module `form` : chaque champ est un widget en lecture seule (un `TextEdit` sur un `&str`, des cases et des listes désactivées), relié à son libellé par `labelled_by`.
- Bibliothèques vérifiées dans les sources d'egui 0.37.0 et dans Context7 : `TextEdit::singleline` perd le focus à Entrée, et `Response::lost_focus` le signale ; `Response::changed` signale une saisie ; `Response::accessible_name` nomme un bouton sans texte ; `egui::Popup` (`from_toggle_button_response`, `open_bool`, `close_behavior(CloseOnClickOutside)`), `egui::Modal`. Le `DatePickerButton` d'egui_extras 0.37 (feature `datepicker`) écrit en dur `Cancel`, `Save`, `Week`, `Mo`… et les noms anglais des mois : il n'est pas utilisé.

## Goals / Non-Goals

**Goals:**
- toute la logique de l'édition (copie, lecture des saisies, boutons actifs, boîte, calendrier) dans `ortelia-presentation`, testée sans interface ; l'interface ne fait que montrer et traduire les interactions en intentions ;
- aucun changement de l'API de `ortelia-model` ;
- un seul chemin pour Appliquer, qu'il vienne du bouton ou de la boîte.

**Non-Goals:**
- un mécanisme d'annulation (undo) : le journal le permettra plus tard ;
- une mise à jour fine des index de la table : elle se recalcule en entier à chaque révision, comme aujourd'hui ;
- un widget de saisie de l'heure.

## Decisions

### D1. La copie de travail ne retient que les différences (`ortelia-presentation`)

`FormView` tient, pour l'objet montré, une liste `edits: Vec<(AttrId, OwnedValue)>` des valeurs que l'utilisateur a changées, et rien d'autre. `FormRef::value` cherche d'abord dans cette liste, puis lit le `Store`. Ainsi :
- un champ non modifié suit la révision du document sans code de plus (exigence « Valeurs à jour ») ;
- une valeur saisie égale à celle du document est retirée de la liste : les boutons redeviennent grisés quand on revient à la valeur de l'objet ;
- deux champs d'un même attribut partagent la même valeur de copie.

Alternative écartée : une copie complète des valeurs à la sélection. Elle obligerait à la rafraîchir à chaque révision, champ par champ, et à comparer toutes les valeurs pour savoir si elle est modifiée.

Comme une `HashMap` serait plus lourde que nécessaire pour une dizaine de champs, la liste est un `Vec` cherché linéairement (comme `Forms::PerClass`).

### D2. Une saisie en cours à la fois, gardée en texte

Le texte d'un `NumberField`, d'un `DateField` ou d'un `DateTimeField` n'est lu qu'au départ du champ. Pendant la frappe, `FormView` garde `typing: Option<(AttrId, String)>` : le texte exact du champ qui a le focus. `FormRef::value` rend ce texte pour ce champ. Au départ du champ (intention `Commit`), le texte est lu (D5) : lisible, il devient une valeur de `edits` ; illisible, il est abandonné, et le champ montre de nouveau la valeur de la copie. Un seul champ a le focus à la fois : une seule saisie en cours suffit.

Les champs de texte (`TextField`, `TextArea`) n'ont pas de saisie en cours : leur texte est la valeur, mis dans `edits` à chaque frappe.

Les boutons sont actifs si `edits` n'est pas vide, ou si la saisie en cours diffère du texte de la valeur de la copie. Appliquer commence par le `Commit` de la saisie en cours : qu'egui ait déjà signalé le départ du champ ou non, le résultat est le même.

### D3. Intentions du formulaire

Comme pour la table, une intention enveloppe celle de la vue :

```rust
pub enum Intent {
    // …
    Form { view: String, intent: FormIntent },
}

pub enum FormIntent {
    /// The text of a field changed: kept as typed (number, date) or set (text).
    Type { attr: AttrId, text: String },
    /// The field lost the focus, or Enter: the text typed is read.
    Commit { attr: AttrId },
    /// A check box, a list, a radio button, or a day of the calendar gave a value.
    Set { attr: AttrId, value: OwnedValue },
    Apply,
    Cancel,
    OpenCalendar { attr: AttrId },
    ShowMonth { year: i16, month: i8 },
    CloseCalendar,
    /// The answer of the dialog of the unapplied changes.
    Resolve(Resolution),
}
```

`FieldCell` expose son `AttrId` (accesseur `attr()`) pour que l'interface construise ces intentions. `Set` porte une `OwnedValue` : pour une case, la présentation fournit la valeur suivante (`FieldValue::Check` donne l'état ; la bascule de l'indéterminé vers vrai est calculée par la présentation dans un accesseur, l'interface ne recalcule rien).

### D4. Appliquer : une transaction, par le `Document`

`FormView::apply(&mut self, document: &mut Document)` ouvre une transaction et appelle `Edit::set` pour chaque entrée de `edits` dont la valeur diffère encore de celle du document ; la transaction est inscrite à la fin du bloc (garde RAII, comme un `std::lock_guard`). Sans différence, la transaction ne contient aucun changement, et `Edit` ne l'inscrit pas (son `Drop` ignore une transaction vide) : la révision ne bouge pas. `edits` est vidé.

Dans `AppState::dispatch`, la vue et le document sont deux champs de `OpenedApp` empruntés séparément (`layout` en mutable, `context.document_mut()` en mutable) : le compilateur l'accepte parce que ce sont deux champs distincts, comme deux références vers deux membres d'un même objet en C++.

Une erreur de `Edit::set` (type de valeur, objet mort) ne peut pas arriver pour une valeur lue selon le type de l'attribut d'un objet vivant : elle est journalisée (`warn!`, avec l'identifiant du message, sans la valeur) et le champ suivant est appliqué.

La table n'a rien à faire : sa révision change, `TableView::prepare` recalcule ses index au début de l'image suivante, et sa sélection reste sur l'objet (exigence « Sélection gardée par objet »).

### D5. Lecture des textes saisis (`ortelia-presentation`, module `format`)

`ValueFormat` gagne `read(&self, attr_type, text) -> Read`, une enum à trois cas : `Read::Unreadable`, `Read::Empty` (valeur retirée) et `Read::Value(OwnedValue)`. Elle se lit mieux qu'un `Option<Option<OwnedValue>>`.

- Entiers : `i64::from_str` après vérification de la forme (signe, chiffres), pour refuser `1_000` ou `+-1`.
- Décimaux : forme vérifiée à la main (signe, chiffres, au plus un séparateur), séparateur remplacé par `.`, puis `f64::from_str` ; résultat fini exigé.
- Dates et dates-heures : `read_date(pattern, conventions, text)`, l'inverse de `render`, parcourt les `PatternItem` du motif :
  - un champ numérique lit de 1 au nombre de chiffres du champ (exactement 4 pour `yyyy`, 1 à 6 pour une fraction) ;
  - un nom de mois est comparé, après `fold`, aux noms complets et abrégés de la langue, point final facultatif ; un nom de jour est reconnu et ignoré ;
  - un texte littéral doit être présent tel quel ;
  - la date est construite par `jiff::civil::Date::new` (qui refuse le 31 février), l'heure par `jiff::civil::Time::new`, puis convertie en `Timestamp` UTC (`Offset::UTC.to_timestamp`).
- `is_reversible(pattern, with_time)` : `yyyy`, un mois, un jour, et pour une date-heure `H` et `m`. Le motif effectif d'un champ est calculé une fois, à la construction de son `FieldCell` : le sien s'il est réversible, sinon celui de la langue. Le même motif sert à l'affichage et à la lecture : on saisit ce qu'on voit.

jiff 0.2.43 (déjà au workspace) : `Date::new`, `Time::new`, `DateTime::to_zoned`/`Offset::to_timestamp`, à vérifier dans Context7 au moment de l'écrire.

### D6. Boîte des modifications non appliquées

`FormView::receive(event)` : si la copie est modifiée (D2) et que l'événement ne porte pas l'objet montré seul, la vue garde l'événement dans `pending: Option<Vec<ObjectId>>` au lieu de changer d'objet. Le broker reste sans état et livre toujours immédiatement : seul le formulaire diffère sa réaction.

Après chaque livraison (`dispatch` d'une intention de table, `prepare`), `AppState` cherche une vue formulaire qui attend (`pending`) et ouvre la boîte `DialogKind::UnappliedChanges { view }`. Si plusieurs vues attendent, elles sont traitées l'une après l'autre : la boîte de la suivante s'ouvre quand la première est fermée.

`DialogViewModel` passe d'un bouton à une liste : `buttons: Vec<DialogButton { text, intent }>`. Les boutons de cette boîte émettent `Intent::Form { view, FormIntent::Resolve(Apply | Discard) }` : la vue applique (D4) ou vide `edits` et `typing`, puis montre l'objet de `pending`, et `AppState` ferme la boîte. `Intent::CloseDialog`, qu'émettent Échap et un clic hors de la boîte, est ignoré pour cette boîte comme pour celle d'une ouverture impossible.

Alternative écartée : une troisième réponse « Rester ». Elle obligerait à rendre à la table son ancienne sélection, donc à faire renvoyer un événement par un widget qui en reçoit un, ce que le broker interdit (exigence « Pas de renvoi »).

### D7. Calendrier : état et grille dans la présentation, dessin dans l'interface

`FormView` tient `calendar: Option<CalendarState { attr, year, month }>`. `OpenCalendar` l'ouvre sur le mois de la date de la copie, ou du jour courant en UTC (`jiff::Timestamp::now()`, seul accès à l'horloge, et seulement sans date). `FormRef::calendar()` rend un `CalendarViewModel` :
- le mois affiché, la liste des noms complets des mois et celle des années (1900 à 2100, plus l'année affichée si elle en sort) ;
- les noms abrégés des jours, du lundi au dimanche ;
- les semaines : `Vec<[Option<CalendarDay { day, selected }>; 7]>`, calculées depuis le jour de la semaine du premier du mois (`Date::weekday`) et le nombre de jours du mois (`Date::days_in_month`) ;
- les intentions de « mois précédent » et « mois suivant », déjà calculées (`ShowMonth` du mois voisin, passage d'année compris).

Les noms viennent de `Conventions` (déjà CLDR, utilisés par les motifs) : ils sont exposés par des accesseurs publics au lieu d'être copiés dans les catalogues Fluent, pour que le calendrier et les dates affichées aient les mêmes noms. Les libellés des trois boutons (`Calendrier`, `Mois précédent`, `Mois suivant`) sont des messages Fluent.

Interface (`ortelia-ui-egui`, nouveau module `calendar`) : le bouton du champ (glyphe `📆`, nommé pour l'accessibilité par `accessible_name`), puis un `egui::Popup` attaché au bouton (`from_toggle_button_response`), dont l'état ouvert vient de la présentation par `open_bool` : l'interface copie le booléen, dessine, et émet `CloseCalendar` s'il est devenu faux (Échap, clic dehors). Les mois et les années sont deux `ComboBox` ; les jours, des `selectable_label` dans une grille de sept colonnes. Les glyphes des boutons de mois (`⏴`, `⏵`) seront vérifiés dans les polices d'egui (`fc-query`), sinon remplacés par `<` et `>`.

Alternative écartée : l'état ouvert et le mois affiché dans la mémoire d'egui, comme le fait egui_extras. La règle du projet met l'état de l'affichage dans la présentation, pour qu'une autre interface (GPUI) n'ait rien à recalculer, et pour tester la grille sans interface.

### D8. Dessin des champs éditables (`ortelia-ui-egui`, module `form`)

- `TextField`, `NumberField`, `DateField`, `DateTimeField` : `TextEdit::singleline` sur une copie locale du texte que donne la présentation (`let mut text = value.clone()`), avec un `id_salt` stable (vue et index de la cellule) pour qu'egui garde le curseur d'une image à l'autre ; `changed()` émet `Type`, `lost_focus()` émet `Commit`. `TextArea` : `TextEdit::multiline`, `changed()` seulement.
- `CheckBox` : une case dont le clic émet `Set` avec la valeur suivante fournie par la présentation ; l'état indéterminé reste dessiné comme aujourd'hui.
- `ComboBox` : une entrée vide (texte vide) puis les littéraux ; `RadioGroup` : `radio_value`.
- Sans objet montré, les widgets sont dessinés désactivés (`add_enabled(false, …)`).
- Les boutons Appliquer et Annuler sont dans un `Panel::bottom` de la vue, hors de la `ScrollArea` du formulaire, actifs selon `FormRef::modified()`.
- La bordure fine des champs en lecture seule (`read_only_frame`) disparaît : un `TextEdit` modifiable a son propre cadre.

### D9. Textes et captures

Nouveaux messages dans `locales/{fr,en}/ui.ftl`, l'enum `Message` et `Message::samples` : titre et texte de la boîte, boutons `Appliquer`, `Annuler`, `Abandonner`, libellés `Calendrier`, `Mois précédent`, `Mois suivant` (`ui-texts`). Captures : `form`, `main_window` et `main_window_en` renouvelées (widgets modifiables, boutons) ; nouvelles `unapplied_changes` et `date_picker`.

## Risks / Trade-offs

- [Le `TextEdit` reçoit à chaque image un texte venu de la présentation : si l'intention `Type` n'était appliquée qu'après l'image suivante, la frappe pourrait sauter] → l'interface envoie l'intention pendant l'image et la présentation l'applique avant la suivante, comme pour le filtre de la table, qui fonctionne déjà ainsi ; un test egui_kittest tape plusieurs caractères de suite.
- [Une `ComboBox` dans un `Popup` : le clic dans sa liste, qui est une autre couche, pourrait compter comme un clic hors du calendrier et le fermer] → test egui_kittest du choix d'une année ; si besoin, `PopupCloseBehavior::IgnoreClicks` et fermeture par Échap, par le bouton ou par le choix d'un jour seulement.
- [La table se recalcule en entier après chaque Appliquer : environ 40 ms de tri sur 100 000 personnes, plus 100 ms de préparation du filtre s'il est actif] → acceptable pour un clic ; la mise à jour fine par `changes_since` reste une piste.
- [Toutes les vues formulaire deviennent éditables, sans lecture seule possible] → accepté jusqu'aux conditions « éditable si… ».
- [Un motif de date non réversible est remplacé par celui de la langue dans un formulaire, et le `format` du champ ne s'y voit plus] → les tables gardent leur motif ; la lecture seule rendra son usage au `format` des champs.
- [`Timestamp::now()` rend la présentation dépendante de l'horloge, pour un calendrier ouvert sans date] → seul ce cas l'utilise ; son test compare au mois du jour courant calculé par le test.

## Open Questions

- Le texte exact des libellés d'accessibilité et l'aspect du jour marqué (couleur de sélection d'egui ou cadre) se régleront sur la capture `date_picker`.
