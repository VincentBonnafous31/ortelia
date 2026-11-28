# Conception : choix-langue

## Context

Motivation et périmètre : voir `proposal.md`. Comportements attendus : voir les spécifications du changement (`ui-language`, `ui-texts`, et les deltas de `labels`, `app-config`, `session-state`, `app-launch` et `ui-snapshots`).

### L'existant

- **La langue est fixée une fois** (`ortelia-presentation`, `AppState::opened`) : c'est `languages[0]`. Un `LabelLookup` de cette langue est passé à `LayoutNode::build`, qui construit les vues :
  - `TableView::new` calcule l'en-tête de chaque colonne et son `ValueFormat`, c'est-à-dire ses conventions (`Conventions::of(lang)`), son motif de date et les libellés des littéraux ;
  - `FormView::new` construit une `FormGrid` par classe. Les libellés, les titres et les textes fixes y sont des `String` déjà traduites.

  Ensuite, rien ne dépend plus de la langue, sauf ce qui a été calculé à partir de ces chaînes.
- **Ce qui est dérivé des textes affichés** : `filter_texts`, le texte plié de chaque ligne, est préparé depuis `format.cell(..)`, donc depuis les dates et les libellés affichés. Le tri, lui, n'en dépend pas : les clés des textes (`text_keys`) sont les valeurs brutes pliées, et les énumérés se trient dans l'ordre du modèle.
- **Les textes d'Ortelia** sont des constantes françaises de `lib.rs` (`TITLE_OPEN_FAILED`, `BUTTON_QUIT`… ; `FILTER_HINT` et `CLEAR_FILTER` sont publiques et lues par `ortelia-ui-egui`). Les lignes des avertissements et des erreurs des sources sont des `String` assemblées à l'ouverture (`format!("source `{id}`: {d}")`, `"missing label …"`), et `DialogViewModel` emprunte ces lignes.
- **Les erreurs des couches basses** sont des enums à paramètres, avec un `Display` anglais : ce changement n'y touche pas (`messages-traduits`).
- **Le titre de la fenêtre** : `CheckedWindow::title` est déjà résolu en `String` par `ortelia-config` (`title`, sinon `name`). L'interface le donne une fois à `ViewportBuilder::with_title`.
- **L'état de session** (`session::load`, `session::save`) n'est lu qu'après une ouverture réussie, puis restauré par `AppState::restore`.
- **Ce qu'offrent les bibliothèques**, vérifié dans Context7 et dans les sources :
  - `fluent-bundle` 0.16.0 (MIT ou Apache-2.0) : `FluentResource::try_new(String)`, `FluentBundle::new(Vec<LanguageIdentifier>)`, `add_resource`, `get_message(id)`, puis `format_pattern(pattern, Some(&args), &mut errors) -> Cow<str>`. `FluentArgs::set(nom, valeur)` accepte des textes et des nombres. Une variable absente des arguments, ou un message inconnu, est une erreur de résolution, rendue dans `errors`. Par défaut, chaque paramètre est entouré des marques U+2068 et U+2069 (`set_use_isolating(false)` les retire). Les pluriels sont choisis selon les catégories du CLDR (`[one]`, `*[other]`) de la langue du bundle ;
  - `unic-langid` 0.9.6 : `LanguageIdentifier`, obtenu par `"fr".parse()` ;
  - `sys-locale` 0.3.2 (MIT ou Apache-2.0, sans dépendance sous Windows ni sous Linux) : `get_locales() -> impl Iterator<Item = String>`, les langues préférées dans l'ordre, en BCP 47 :
    - sous Unix, lues dans `LANGUAGE` (découpée aux `:`), puis `LC_ALL`, `LC_MESSAGES` et `LANG`. Les valeurs vides sont sautées, l'encodage et le modificateur sont retirés, et `_` devient `-` : `fr_FR.UTF-8@euro` donne `fr-FR`. `C.UTF-8` donne `C`, sans traitement particulier ;
    - sous Windows, c'est `GetUserPreferredUILanguages` : les langues d'affichage, et non le format régional ;
  - egui 0.37.0, vérifié dans les sources du registre Cargo de WSL2 : `egui::MenuBar::new().ui(ui, |ui| ..)`, à placer dans un `Panel::top` (`containers/menu.rs`) ; `Ui::menu_button`, `Ui::radio(selected, texte) -> Response`, `Ui::close()` ; `Context::send_viewport_cmd(ViewportCommand::Title(..))`.

## Goals / Non-Goals

**Goals :**
- Une seule voie pour les textes qui dépendent de la langue : l'ouverture, c'est-à-dire la construction dans la langue de départ, et le changement de langue appellent les mêmes fonctions de calcul des libellés.
- La langue de départ et tout le calcul des textes dans `ortelia-presentation`, testés sans interface et sans dépendre du poste : la présentation ne lit jamais le système.
- Des textes d'Ortelia tous dans les catalogues, et des catalogues vérifiés par des tests.

**Non-Goals :**
- Aucune traduction du détail des erreurs des couches basses (`messages-traduits`). La structure des avertissements et des erreurs posée ici (D5) est celle où ces messages viendront se brancher.
- Aucun catalogue chargé depuis un fichier à l'exécution, et aucun texte d'Ortelia fourni par une application.
- Aucun observateur ni rappel : le changement de langue passe par une intention, comme le reste.

## Decisions

### D1. Une langue courante, résolue par la présentation (`ortelia-presentation`, nouveau module `language`)

L'application ouverte a une langue courante, un élément de `languages`. Elle sert aux libellés (`LabelLookup`), aux conventions des valeurs (`Conventions`) et au choix du catalogue des textes d'Ortelia (D4).

```rust
/// The language of `languages` that `candidate` comes close to: the same code first, else the
/// same language alone (the part before the first `-` or `_`). Case and separator do not count.
pub fn closest<'a>(languages: &'a [String], candidate: &str) -> Option<&'a str>;

/// The language at the opening: the saved choice if `languages` has it, else the first system
/// language that comes close to one of `languages`, else the first of `languages`.
pub fn initial(languages: &[String], saved: Option<&str>, system: &[String]) -> Initial;

pub struct Initial {
    pub language: String,
    /// `true` if it is the saved choice: then it stays the user's choice (D10).
    pub chosen: bool,
}
```

- **Rapprochement** : les deux codes sont mis en minuscules, et `_` devient `-`. On cherche d'abord un code égal dans tout `languages`, puis une langue seule égale, la première de `languages` qui convient. Ainsi `fr_CA` va à `fr-CA` plutôt qu'à `fr-FR`, et `en-US` va à `en-GB` s'il n'y a pas d'autre anglais (`ui-language`, « Rapprochement des codes de langue »).
- **Choix enregistré** : comparé au code entier seulement (`closest` sans repli sur la langue seule). Il a été écrit depuis `languages`.
- **Français ou non** : une seule fonction, `is_french(lang)`, vraie si la langue seule est `fr`. Elle sert aux conventions (`Conventions::of` l'appelle, sans changer de comportement) et au choix du catalogue (D4).
- **Sans application** (l'ouverture a échoué, donc pas de `languages`) : la langue des textes est la première, parmi la langue enregistrée puis les langues du système, dont la langue seule est `fr` ou `en`, et sinon l'anglais.

*Autre possibilité écartée* : une langue des textes d'Ortelia réglable à part de celle des libellés. Deux réglages pour une seule interface, sans besoin connu.

### D2. Les langues du système lues par l'exécutable (`ortelia`, `sys-locale` 0.3.2)

```rust
// crates/ortelia/src/main.rs
let system: Vec<String> = sys_locale::get_locales().collect();
tracing::info!(languages = ?system, "system languages");
let state = AppState::open_with_session(&file, &system);
tracing::info!(language = state.language(), "current language");
```

- `AppState::open(path)` ne change pas de signature. Il ouvre sans état de session et sans langue du système, donc dans la première langue. Les tests, les captures d'images et `table-bench` restent ainsi indépendants du poste. Sans cela, la CI Windows, dont le runner est en `en-US`, ouvrirait l'annuaire en anglais, et WSL2, en `C.UTF-8`, en français.
- `AppState::open_with_session(path, system: &[String])` reçoit la liste. Rust n'a pas de paramètre par défaut : les tests passent `&[]` ou une liste fixée.
- `C` et `POSIX` ne demandent aucun traitement : aucune langue ne s'en rapproche.
- **Couches** : seul `ortelia` (couche 5) interroge le système. `sys-locale` n'est pas une bibliothèque d'interface, et la règle des couches n'a rien à y redire.

*Autres possibilités écartées* :
- lire la langue dans la présentation : les tests dépendraient du poste ;
- lire `LANG` à la main : cela ne couvre pas Windows.

### D3. Les catalogues Fluent (`ortelia-presentation`, nouveau module `texts`, `fluent-bundle` 0.16.0, `unic-langid` 0.9.6)

L'équivalent Java est un `ResourceBundle` par langue, des messages au format `MessageFormat`, et `ChoiceFormat` pour les pluriels. Les deux catalogues sont des fichiers du dépôt, inclus dans l'exécutable à la compilation :

```
crates/ortelia-presentation/locales/fr.ftl
crates/ortelia-presentation/locales/en.ftl
```

```ftl
# fr.ftl
dialog-open-failed = Impossible d'ouvrir l'application
button-quit = Quitter
status-warnings = { $count ->
    [one] ⚠ { $count } avertissement
   *[other] ⚠ { $count } avertissements
}
missing-label = libellé manquant : `{ $key }` ({ $lang })
source-line = source `{ $source }` : { $detail }
```

**Côté Rust, un enum des messages** : il donne à chaque message un identifiant et des paramètres typés. Les identifiants en texte ne sont écrits qu'à un seul endroit, dans `Message::id`.

```rust
/// A text of Ortelia itself, with its parameters.
pub enum Message<'a> {
    OpenFailed,
    Quit,
    /// The status bar: `⚠ 3 avertissements`.
    WarningCount { count: usize },
    MissingLabel { key: &'a str, lang: &'a str },
    /// A line about a source: its identifier, then the detail written by the lower layers.
    SourceLine { source: &'a str, detail: &'a str },
    // ...
}

impl Message<'_> {
    fn id(&self) -> &'static str { /* one arm per variant: "dialog-open-failed"… */ }
    fn args(&self) -> FluentArgs<'_> { /* the parameters, by name */ }
}

/// The two catalogs, parsed once per `AppState`.
pub struct Catalog {
    french: FluentBundle<FluentResource>,
    english: FluentBundle<FluentResource>,
}

impl Catalog {
    pub fn new() -> Catalog; // include_str!, then set_use_isolating(false) on each bundle
    pub fn text(&self, language: TextLanguage, message: &Message<'_>) -> String;
}
```

- **Propriété** : le `Catalog` appartient à l'`AppState`, et il est construit avec lui. Lire deux petits fichiers prend moins d'une milliseconde. `FluentBundle` (la version non concurrente) n'est pas `Sync`, car ses mémos sont dans un `RefCell`, l'équivalent d'un champ `mutable` en C++ ; un `static` partagé demanderait `fluent_bundle::concurrent::FluentBundle`. L'`AppState` n'est partagé entre aucun thread : la version simple suffit.
- **Erreurs** :
  - un catalogue qui ne se lit pas est une erreur de programmation, couverte par les tests : `expect`, avec le nom du fichier ;
  - une erreur de résolution, par exemple une variable absente, est journalisée en `WARN`, en anglais, avec l'identifiant du message, et le texte rendu par Fluent est affiché quand même ;
  - un message introuvable s'affiche sous son identifiant, comme un libellé manquant.
- **Tests des catalogues** (`ui-texts`, « Catalogues complets ») :
  1. les deux fichiers ont exactement les mêmes identifiants. Ils sont lus par `FluentResource::entries()`, et un message en trop ou en moins est cité ;
  2. `Message::samples()`, une fonction de test qui donne un exemple de chaque variante, se rend sans erreur dans les deux langues, sans U+2068 ni U+2069 ;
  3. les identifiants des exemples sont exactement ceux des fichiers : un message des fichiers que rien n'emploie est cité.

  Une variante oubliée à la fois dans `samples` et dans les fichiers échapperait au test 3. `Message::id` est un `match` exhaustif, ce qui la rend visible à la relecture.

*Autres possibilités écartées* (exploration du 2026-11-28) :
- un `match` Rust par langue : complet par construction, sans dépendance, mais les phrases seraient dans le code, et une langue de plus demanderait un fichier Rust ;
- un catalogue au format des libellés de `app.json` : il faudrait réécrire à la main les paramètres et les pluriels.

### D4. Langue des textes d'Ortelia (`texts`)

```rust
pub enum TextLanguage { French, English }

impl TextLanguage {
    pub fn of(lang: &str) -> TextLanguage; // French if is_french(lang), else English
}
```

Chaque `AppState` garde sa `TextLanguage`, recalculée à chaque changement de langue : celle de la langue courante, ou celle de D1 sans application.

### D5. Les textes dérivés, recalculés en un seul endroit (`AppState`)

`AppState` garde ce qui ne dépend pas de la langue sous forme structurée, et les textes rendus dans des caches recalculés par une seule méthode, `refresh_texts`. Elle est appelée à l'ouverture et à chaque changement de langue.

Les avertissements de la configuration, les diagnostics et les erreurs des sources sont déjà gardés sous forme structurée par l'`AppContext` (`warnings()`, `sources()`) : `refresh_texts` les y relit à chaque fois. Seules les clés des libellés manquants de la langue courante sont gardées à part (`missing_labels`), puisqu'elles changent avec elle. *(Écart à la première version de cette conception, constaté à l'application : les enums `Warning` et `SourceProblem` prévus recopiaient ce que l'`AppContext` garde déjà.)*

```rust
/// The fixed texts of Ortelia in the current language, rendered once per language.
pub struct UiTexts {
    pub filter_hint: String,
    pub clear_filter: String,
    pub menu_view: String,
    pub menu_language: String,
    // titles and buttons of the dialogs…
}
```

- **Rendu** : un avertissement de la configuration donne son `Display` (en anglais jusqu'à `messages-traduits`). Un diagnostic et une erreur de chargement donnent `Message::SourceLine`, dont le détail est le `Display` du diagnostic ou le `user_message` de l'erreur. Les libellés manquants, les diagnostics et les erreurs non listés sont des messages du catalogue (`MissingLabel`, `MoreDiagnostics`, `MoreErrors`).
- **Lignes empruntées** : `warning_lines: Vec<String>` et `source_error_lines: Vec<String>` restent des caches, ce qui permet à `DialogViewModel` de continuer à les emprunter. Ses champs `title` et `button` passent de `&'static str` à `&str`, empruntés aux `UiTexts`. La suite d'une liste (`… et 5 autres`) est rendue par `dialog()`, quand la boîte est montrée.
- **Barre d'état** : `status_bar: Option<String>`, rendu par `refresh_texts` depuis le nombre d'avertissements, qui compte aussi les diagnostics non listés.
- **Erreurs d'ouverture** : `open_errors: Vec<String>` ne change pas. Ses lignes (`{fichier}: {erreur}`) ne contiennent aucun texte d'Ortelia, et elles servent aussi à la sortie d'erreur et au journal, en anglais (D11).
- `FILTER_HINT` et `CLEAR_FILTER` disparaissent. L'interface lit `AppState::texts() -> &UiTexts`.

### D6. Le changement de langue à chaud (`AppState`, `LayoutNode`, `TableView`, `FormView`)

```rust
pub enum Intent {
    // ...
    /// The user chose a language: a code of `languages`.
    SetLanguage(String),
}
```

`AppState::dispatch(Intent::SetLanguage(code))` :
1. ne fait rien sans application, si `languages` n'a pas ce code, ou si c'est déjà la langue courante ;
2. sinon, change la langue courante, note le choix de l'utilisateur (`chosen_language`, D10) et crée un `LabelLookup` de la nouvelle langue ;
3. passe ce lookup à `LayoutNode::relabel`, qui le transmet à chaque vue :
   - `TableView::relabel` recalcule, pour chaque colonne, l'en-tête, les libellés des littéraux et les conventions de son `ValueFormat`. Il garde l'attribut, la place, la largeur et l'alignement de chaque colonne, ainsi que le tri, le filtre et la sélection. Il vide `filter_texts` et `rows_for`, que la prochaine image refait dans la nouvelle langue, et laisse `sorted` intact ;
   - `FormView::relabel` reconstruit ses `FormGrid` par `form_of`, comme à l'ouverture, et garde l'objet montré. Une grille ne garde que des définitions et des textes : aucun état n'est perdu. L'interface mesure les largeurs minimales à chaque image ;
4. recalcule le titre de la fenêtre (D9), remplace les `Warning::MissingLabel` par les clés manquantes du nouveau lookup, puis appelle `refresh_texts`.

**Une seule voie** : `TableView::new` et `FormView::new` construisent leur structure, puis appellent leur propre `relabel`. Les libellés n'ont qu'un code de calcul, qu'on ouvre l'application ou qu'on change de langue.

**Coût** : quelques dizaines de libellés. Sur 100 000 lignes, seule la préparation du filtre est refaite, et seulement si un filtre est actif : environ 100 ms mesurées en release (`table-bench`), sous le seuil d'une seconde de `table-view`.

*Autre possibilité écartée* : reconstruire toute la disposition, puis restaurer son état par le mécanisme de l'état de session. On perdrait la sélection et l'objet montré, qui ne sont pas dans l'état de session. L'arbre d'egui_tiles, construit une fois depuis la disposition, devrait aussi être refait.

### D7. La barre de menus (`ortelia-presentation` et `ortelia-ui-egui`, egui 0.37.0)

La présentation fournit le contenu du menu, et l'interface ne fait que le dessiner :

```rust
pub struct MenuViewModel<'a> {
    pub view: &'a str,      // « Affichage »
    pub language: &'a str,  // « Langue »
    /// Greyed out with a single language.
    pub enabled: bool,
    pub items: Vec<LanguageItem<'a>>,
}

pub struct LanguageItem<'a> {
    pub code: &'a str,
    pub name: String, // D8
    pub selected: bool,
}

impl AppState {
    /// `None` without application: no menu bar.
    pub fn menu(&self) -> Option<MenuViewModel<'_>>;
}
```

```rust
// ortelia-ui-egui: before the bottom and central panels, as egui requires
egui::Panel::top("menu_bar").show(ui, |ui| {
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button(menu.view, |ui| {
            ui.add_enabled_ui(menu.enabled, |ui| {
                ui.menu_button(menu.language, |ui| {
                    for item in &menu.items {
                        if ui.radio(item.selected, &item.name).clicked() {
                            intents.push(Intent::SetLanguage(item.code.to_owned()));
                            ui.close();
                        }
                    }
                });
            });
        });
    });
});
```

Sous egui_kittest, le test ouvre `Affichage` par un clic, puis `Langue` par un clic (vérifié dans egui 0.37.0 : `SubMenuButton` s'ouvre au clic comme au survol), puis clique sur `English`.

### D8. Le nom des langues (`language`)

C'est une table statique, indexée par la langue seule, avec le nom de chaque langue dans cette langue même. Elle couvre au moins `fr` Français, `en` English, `de` Deutsch, `es` Español, `it` Italiano, `pt` Português et `nl` Nederlands.
- Un code qui précise une région donne `nom (code)` : `English (en-GB)`.
- Une langue absente de la table a son code pour nom.

Le nom ne dépend pas de la langue courante : on retrouve sa langue même dans un menu dans une langue qu'on ne lit pas.

### D9. Le titre de la fenêtre en clé de libellé (`ortelia-config`, format 0.8 ; `ortelia-presentation` ; `ortelia-ui-egui`)

- **Format** : `WindowDef::title` reste un `Option<String>`, mais sa documentation, reprise dans le schéma, dit que c'est une clé de libellé. `APP_FORMAT_VERSION` passe à `0.8`. `CheckedWindow::title` devient `Option<String>`, la clé ; `CheckedApp::name` sert de repli.
- **Clés citées** : `check_labels` reçoit les clés des formulaires et celle du titre, qui n'a pas à désigner le modèle (`labels`, « Clé qui ne désigne rien »).
- **Présentation** : le titre est `lookup.key(clé)`, qui rend `#clé#` et note la clé manquante, sinon `name`. Il est recalculé à chaque changement de langue (D6).
- **Interface** : `OrteliaApp` garde le dernier titre demandé au système. À chaque image, si le titre de la présentation en diffère, l'interface envoie `ctx.send_viewport_cmd(ViewportCommand::Title(..))` et le retient. Le titre initial reste celui de `ViewportBuilder::with_title`. C'est le principe de `WindowTracker` pour la taille : comparer, puis envoyer une seule fois.

### D10. La langue dans l'état de session (`session`, `AppState::open_with_session`)

```rust
pub struct SessionFile {
    pub format_version: String,
    /// The language chosen by the user; absent if they never chose one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    // window, views, containers
}
```

- **Lecture avant l'ouverture** : `open_with_session` calcule le chemin du fichier d'état et le lit (`session::load`, indulgent comme aujourd'hui) **avant** d'ouvrir l'application. La langue enregistrée sert alors à `language::initial`, si l'ouverture réussit, ou à la langue des textes de D1, si elle échoue. Les vues sont construites directement dans la bonne langue, et aucun libellé manquant d'une autre langue n'est journalisé. Le reste de l'état est restauré après l'ouverture, comme aujourd'hui, depuis le même `SessionFile` lu une seule fois.
- **Choix de l'utilisateur** : `chosen_language: Option<String>` vaut la langue enregistrée si `languages` la contient (`Initial::chosen`), puis chaque langue reçue par `SetLanguage`. `AppState::session()` écrit `chosen_language`, et non la langue courante : une application dont l'utilisateur n'a jamais choisi la langue continue de suivre le système.
- **Compatibilité** : le format reste en version `"1"`. Une version antérieure d'Ortelia ignore la clé `language`, comme toute clé inconnue.

### D11. Journal et sortie d'erreur en anglais

Rien ne passe des catalogues au journal :
- les lignes `tracing` gardent leurs textes anglais, comme `missing label` dans `LabelLookup` ;
- la sortie d'erreur de `main.rs` écrit `open_errors()`, dont les lignes viennent des `Display` anglais (D5) ;
- l'aide et les erreurs de la ligne de commande ne changent pas.

`messages-traduits` devra garder cette séparation quand les erreurs passeront par le catalogue : le journal par `Display`, la fenêtre par le catalogue.

## Risks / Trade-offs

- **[Marques d'isolation de Fluent]** Les polices d'egui n'ont pas U+2068 ni U+2069, et egui_kittest panique sur un glyphe absent. → `set_use_isolating(false)` sur les deux bundles, et le test 2 de D3 refuse ces caractères.
- **[Sous-menus dans egui_kittest]** egui 0.37 ouvre un sous-menu au survol ou au clic. → Vérifié à l'application : un clic de `Node::click` ouvre le sous-menu, sans survol.
- **[Commande de titre observable dans un test]** → Vérifié à l'application : `Harness::output()` donne la `FullOutput` de la dernière image, dont les commandes de chaque fenêtre (`viewport_output`). Le test lit `ViewportCommand::Title` ; la comparaison du titre est aussi isolée dans `TitleTracker` (module `menu` de `ortelia-ui-egui`), testé à part.
- **[Langue d'affichage et format régional sous Windows]** `sys-locale` donne la langue d'affichage. Un Windows en anglais avec un format régional français ouvre en anglais, avec des dates à l'anglaise. C'est accepté (`proposal.md`, hors périmètre), et le menu permet de choisir.
- **[Variante de message oubliée par les tests]** Voir D3. → `Message::id` est exhaustif, et la revue de code le vérifie.
- **[Changement de format]** Tous les textes `app.json` des tests passent de `"0.7"` à `"0.8"`, ce qui fait une modification mécanique dans de nombreux fichiers. → Un seul remplacement, vérifié par `cargo test`.
- **[Captures]** La barre de menus décale tout le contenu : `main_window` et `form` changent, mais pas `open_error`, sans barre de menus. → Regarder chaque image avant de la versionner.
- **[Avertissements journalisés de nouveau]** Passer plusieurs fois d'une langue à l'autre journalise à chaque fois les libellés manquants de la nouvelle langue. C'est voulu (`labels`, « Libellés manquants recalculés au changement de langue ») : un changement de langue est rare.

## Migration Plan

- `app.json` 0.7 est refusé, comme à chaque version, sans migration : `examples/annuaire/app.json` passe au format 0.8, avec `"title": "annuaire.titre"` et ses libellés `Annuaire` et `Directory`. Les applications générées par `cargo xtask gen-data --model annuaire` recopient ce fichier.
- Un `app.session.json` existant reste valide. La clé `language` n'y apparaît qu'après un premier choix dans le menu.
- Pour revenir en arrière, il suffit d'annuler le changement : aucune donnée n'est convertie.
