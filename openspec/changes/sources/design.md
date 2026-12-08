# Conception : sources

## Context

Voir `proposal.md` pour la motivation. État actuel :

- **`ortelia-config`** (`app.rs`, `check.rs`) :
  - `SourceDef` est une structure, avec `id`, `format`, `file` obligatoire, `target` et `readOnly` ; `CheckedSource` la reprend, cible résolue en `TargetPath`.
  - `ActionDef` a quatre variantes (`Create`, `Delete`, `SaveAll`, `Quit`) ; `CheckedActionKind` les reprend.
  - Une action de la fenêtre (`SaveAll`, `Quit`) est admise dans la barre de menus, et son raccourci doit être unique parmi toutes les actions.
- **`ortelia-service`** (`app.rs`) :
  - `AppContext::open` crée le squelette (objets intermédiaires des cibles), puis lit chaque source par `load_source`, la résolution des références suspendue pendant les lectures. `read_and_integrate` lit d'abord le fichier dans un fragment, puis le greffe par `Edit::replace` en une transaction.
  - `SourceState` porte `file: PathBuf` et `SourceStatus::Loaded { integrated_at, saved_at, holder_alive }` ou `Failed`.
  - `modified_sources()` parcourt les transactions depuis `saved_at` de chaque source ; `save(index)` écrit au `file` ; `write_source(index, path)` écrit ailleurs sans rien changer.
- **`ortelia-model`** :
  - `Edit::replace(target, fragment)` vide la branche (`Store::clear_reference` ou `replace_root`), et les liens vers les anciens objets deviennent des références non résolues (`unlink_deleted`) ; il enregistre `Change::Replaced`.
  - À la fin de la transaction, `Drop for Edit` résout de nouveau les références (D57).
  - `Edit::set_defaults(obj)` pose les valeurs par défaut (D88).
- **`ortelia-presentation`** (`lib.rs`, `menu.rs`, `actions.rs`, `session.rs`, `tree.rs`) :
  - `AppState` garde `modified: bool` pour toute l'application, recalculé au plus une fois par révision (`refresh_modified`), et `save(close_after)` écrit toutes les sources modifiées.
  - Les boîtes sont des `DialogKind`, et `dialog_shown()` bloque actions et raccourcis.
  - `menu::window_action_applies` donne l'applicabilité de `SaveAll` et `Quit`. Les intentions sont `Intent::Save`, `RequestClose` et `Action { view, action }`.
  - L'état de session (`SessionFile`) est lu avant l'ouverture par `open_with_session`.
- **`ortelia-ui-egui`** : pas de boîte de choix de fichier. L'essai (`docs/essais/boite-fichier.md`, D92–D94) retient `rfd` 0.18 en appel asynchrone attaché à la fenêtre.

## Goals / Non-Goals

**Goals :**
- une source a un emplacement facultatif et un état modifié qui lui est propre, gardés par `ortelia-service` ;
- les cinq opérations sur une source sont des actions déclarées, exécutées par `AppState`, et testées sans interface ;
- la boîte de choix de fichier est une demande de la présentation, à laquelle l'interface répond par une intention : les tests de la présentation et de l'interface répondent sans boîte ;
- la boucle de l'éditeur (Nouveau modèle, construction, Enregistrer sous, puis utilisation par l'annuaire) fonctionne.

**Non-Goals :**
- pas de lecture en tâche de fond : Ouvrir et Recharger lisent dans la boucle de l'interface, comme l'ouverture ;
- pas de sources `Rest` ou `Plugin`, mais la forme polymorphe leur laisse la place ;
- pas d'annulation (undo) : une source modifiée le reste jusqu'à son enregistrement, sa relecture ou sa remise à vide ;
- pas de vérification que deux sources n'ont pas le même emplacement après un Enregistrer sous ;
- pas de message quand aucune boîte de choix n'existe sous Linux : c'est une annulation, visible dans le journal.

## Decisions

### D95. Source polymorphe dans `ortelia-config`

`SourceDef` devient une enum marquée par `_type_` :

```rust
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum SourceDef {
    File(FileSourceDef),
}

pub struct FileSourceDef {
    pub id: String,
    pub format: SourceFormat,
    pub file: Option<String>,
    pub target: String,
    pub label: Option<String>,
    pub read_only: bool,
}
```

Ce n'est que la forme du fichier, comme l'enum `ActionDef` (en Java : une interface scellée dont `File` serait la seule implémentation). `CheckedSource` reste une structure plate, avec `file: Option<String>` et `label: Option<String>` : un seul genre ne justifie pas encore une enum vérifiée. `Rest` ajoutera une variante à `SourceDef` et un champ de genre d'accès à `CheckedSource`, qui déterminera les opérations possibles.

Le format de `app.json` passe à 0.18 (`APP_FORMAT_VERSION`). Les exemples sont réécrits, et le schéma est régénéré par `cargo xtask gen-schemas`.

### D96. Actions de source dans `ortelia-config`

Cinq variantes de `ActionDef` partagent une même structure. serde ne combine pas `flatten` et `deny_unknown_fields`, d'où cette structure répétée par variante, comme pour `Create` et `Delete` :

```rust
pub struct SourceActionDef {
    pub id: String,
    pub label: Option<String>,
    pub shortcut: Option<String>,
    pub source: Option<String>,
}
// ActionDef::{NewSource, OpenSource, ReloadSource, SaveSource, SaveSourceAs}(SourceActionDef)
```

Une fois vérifiée :

```rust
pub enum SourceOp { New, Open, Reload, Save, SaveAs }

// CheckedActionKind
Source { op: SourceOp, source: Option<usize> } // indice dans `sources`
```

- `CheckedActionKind::needs_widget()`, qui existe déjà, vaut aussi vrai pour `Source { source: None, .. }` : une action de source qui nomme sa source est une action de la fenêtre. La barre de menus et l'unicité des raccourcis de la fenêtre s'appuyaient déjà sur cette méthode.
- Nouvelles erreurs de vérification :
  - `UnknownActionSource { action, source }` ;
  - le refus d'une action de source sans `source` dans la barre de menus, qui reprend l'erreur existante des actions qui demandent une sélection.
  
  Chacune a son exemple et son message dans `config.ftl`, dans les deux langues.
- Une action de source sans `source` peut être citée par une table ou un arbre, sans autre condition : la source se déduit à l'exécution (D99).
- Les clés de libellé des sources sont comptées comme utilisées par l'avertissement des clés qui ne désignent rien. Le libellé manquant d'une source donne l'avertissement habituel et le texte `#clé#`.

### D97. État d'une source dans `ortelia-service`

```rust
pub struct SourceState {
    pub id: String,
    /// The current location: `None` for a source never read nor saved.
    pub location: Option<PathBuf>,
    /// The `file` of `app.json`, resolved from its folder.
    pub default_file: Option<PathBuf>,
    pub target: Target,
    pub read_only: bool,
    pub status: SourceStatus,
}
```

`SourceStatus::Loaded { saved_at, holder_alive }`, ou `Failed(SourceError)`. Une source sans fichier est `Loaded` dès l'ouverture, sur une branche vide (D98).

Nouvelles opérations de `AppContext`, chacune en une transaction au plus :

| Méthode | Effet |
|---|---|
| `open_with(path, &[SourceLocation])` | ouvre comme `open`, mais lit chaque source nommée depuis l'emplacement donné ; si ce fichier n'existe pas, lit le `file` par défaut et le signale par le même `SourceLocation`, rendu avec le contexte (`missing_files()`) ; `open(path)` appelle `open_with(path, &[])` |
| `reset_source(i)` | vide la branche (D98) ; plus d'emplacement ; `Loaded`, enregistrée à la nouvelle révision |
| `load_source_from(i, path) -> Result<usize, SourceError>` | lit le fichier dans un fragment, hors du document, puis, si la lecture réussit, remplace la branche ; l'emplacement devient `path` ; `Loaded` enregistrée à la nouvelle révision. En cas d'échec, rien ne change : ni branche, ni emplacement, ni état |
| `reload_source(i)` | `load_source_from(i, emplacement)` |
| `save_source_as(i, path) -> Result<usize, SaveError>` | `write_source(i, path)`, puis l'emplacement devient `path`, enregistrée à la révision courante ; après un échec, rien ne change |
| `is_source_modified(i) -> bool` | le calcul d'aujourd'hui, pour une source ; `modified_sources()` s'appuie dessus |

`save(i)` demande un emplacement : appelée sans emplacement, c'est une faute du programme (`# Panics`, comme pour un indice faux). La présentation ne l'appelle qu'avec un emplacement.

Chaque opération journalise l'identifiant de la source, l'opération, le chemin et le nombre d'objets, ou le `Display` de l'erreur, jamais une valeur des données.

### D98. Branche vide dans `ortelia-model`

`Edit::reset(target) -> Option<ObjectId>` vide une branche dans la transaction courante :
- liste : vidée (`clear_reference`), aucun objet de tête ;
- référence simple : vidée, puis un objet de la classe cible de la référence est créé et reçoit ses valeurs par défaut (`set_defaults`), si cette classe est concrète ; sinon la branche reste vide ;
- racine : un nouvel objet de la classe de la racine, avec ses valeurs par défaut, remplace l'ancien (`replace_root`).

Les liens vers les anciens objets deviennent non résolus, comme pour `replace`, et la transaction enregistre un `Change::Replaced { target, objects }`. Le suivi des modifications, l'arbre et la validation ne voient donc qu'un genre de remplacement.

Une source sans `file` démarre par `reset` de sa branche pendant l'ouverture, avant la résolution des références.

### D99. Source déduite de la sélection, dans `ortelia-presentation`

`actions::source_of(selected, context) -> Option<usize>` :
1. Pour chaque objet sélectionné, on remonte ses conteneurs jusqu'à trouver la cible d'une source : le couple (parent, référence) d'une `Target::Reference`, ou la racine pour `Target::Root`. Tous les objets doivent donner la même source.
2. Sinon, pour un seul objet sélectionné, on cherche la source dont il porte la référence cible, à condition qu'il n'y en ait qu'une.

`ActionTarget` gagne une variante `Source { op, source }`. L'applicabilité suit la spécification : lecture seule, échec, emplacement, état modifié.

Coût : une remontée par objet sélectionné, de la profondeur du modèle, pour chaque source ; le bandeau la calcule à chaque image. Quand les objets sélectionnés ont tous le même conteneur, le cas d'une table, une seule remontée suffit, pour le conteneur.

### D100. Exécution des actions de source par `AppState`

Une action de la fenêtre émet `Intent::WindowAction { action }`. Une action citée par un widget passe par l'existant `Intent::Action { view, action }`. Les deux aboutissent à `run_source_action(op, source)` :

- **Nouveau, Ouvrir et Recharger** : si la source est modifiée, la boîte `DialogKind::SaveSourceFirst { source, op }` s'ouvre (intentions `SaveSourceFirst` et `DiscardSourceChanges` ; Annuler est `CloseDialog`). Sinon, l'opération se fait :
  - Nouveau : `reset_source` ;
  - Ouvrir : une demande de fichier (D101), en attente `Pending::Open { source }` ;
  - Recharger : `reload_source`.
- **Enregistrer** : `save(i)` s'il y a un emplacement, sinon comme Enregistrer sous.
- **Enregistrer sous** : une demande de fichier, en attente `Pending::SaveAs { source, then: Option<SourceOp> }`. `then` est l'opération qui attendait l'enregistrement, après la réponse Enregistrer de la boîte `SaveSourceFirst`.
- **Enregistrer, `SaveAll`** : écrit d'abord les sources modifiées qui ont un emplacement, puis met les autres dans `Pending::SaveAll { queue, errors, close_after }` et émet une demande pour la première. Chaque réponse écrit la source et passe à la suivante. Une annulation vide la file et abandonne `close_after`. À la fin, s'il y a des erreurs, la boîte `SaveFailed` les montre toutes ; sinon, la fenêtre se ferme si `close_after`. La réponse Enregistrer de la boîte de fermeture appelle ce même chemin, avec `close_after`.
- **Après un remplacement de branche** :
  - les sélections perdent leurs objets morts et le formulaire abandonne une copie de travail dont l'objet est mort, comme après une suppression ;
  - l'arbre et les tables se recalculent à la révision, comme aujourd'hui.
  
  Un échec d'Ouvrir ou de Recharger ouvre la boîte `DialogKind::SourceOpenFailed`, dont les lignes sont rendues comme celles d'une source en échec (`SourceError::user_messages`).
- **Suivi des modifications** :
  - `AppState` garde un drapeau par source, `modified: Vec<bool>`. Une fois par révision, il ne recalcule que les sources qui ne sont pas encore modifiées : sans annulation, une source modifiée le reste.
  - Enregistrer, Recharger et Nouveau remettent le drapeau de la source à faux.
  - `is_modified()` vaut vrai si au moins une source l'est, et l'astérisque du titre ne change pas.

### D101. Demande de fichier, de la présentation à l'interface

```rust
pub struct FileRequest {
    pub id: u64,                 // increases with each request
    pub mode: FileMode,          // Open or Save
    pub filter_name: String,     // « Fichiers JSON », in the current language
    pub extensions: Vec<String>, // ["json"]
    pub folder: Option<PathBuf>,
    pub file_name: Option<String>,
}
```

- `AppState::file_request() -> Option<&FileRequest>` donne la demande en attente. Tant qu'elle existe, `dialog_shown()` est vrai : ni action, ni raccourci, ni autre boîte.
- La réponse est `Intent::FileChosen { id, path: Option<PathBuf> }`. Une réponse d'un autre identifiant, ou sans demande en attente, est ignorée.
- Une demande de fermeture pendant une demande de fichier abandonne celle-ci et ce qu'elle portait (file d'enregistrement comprise), puis est traitée comme d'habitude. La réponse qui arrive après, d'un identifiant périmé, est ignorée.
- Dossier et nom de départ :
  - pour Ouvrir, le dossier de l'emplacement, sinon celui du `file`, sinon celui de `app.json` ;
  - pour Enregistrer sous, le dossier et le nom de l'emplacement, sinon ceux du `file`, sinon le dossier de `app.json` et `<id>.json`.

### D102. Boîte native dans `ortelia-ui-egui`

Module `file_dialog`, derrière un trait, pour que les tests remplacent la boîte (en Java : une interface injectée dans l'application) :

```rust
pub trait FileChooser {
    /// Starts the dialog of `request`, without blocking.
    fn start(&mut self, request: &FileRequest, frame: &eframe::Frame, ctx: &egui::Context);
    /// The answer of the dialog started, once it came: (id, chosen path or None).
    fn poll(&mut self) -> Option<(u64, Option<PathBuf>)>;
}
```

- **`RfdChooser`**, la boîte réelle :
  - `start` construit dans `ui` un `rfd::AsyncFileDialog` (rfd 0.18.0 : `add_filter`, `set_directory`, `set_file_name`, `set_parent(frame)`, puis `pick_file()` ou `save_file()`) ;
  - le futur est attendu sur un fil (`std::thread::spawn` et `pollster::block_on`, pollster 1.0), qui envoie le chemin (`FileHandle::path`) par un `std::sync::mpsc::channel`, puis réveille la boucle par `ctx.request_repaint()` ;
  - ces appels sont ceux que l'essai a vérifiés dans les sources de rfd 0.18.0 (cas « futur créé sur le fil principal, attendu sur un autre »).
- **`OrteliaApp`** garde un `Box<dyn FileChooser>` et l'identifiant de la dernière demande lancée : une demande n'est lancée qu'une fois, quelle que soit la durée de son attente. À chaque image, `poll` donne l'éventuelle `Intent::FileChosen`.
- **Tests** : `ScriptedChooser` enregistre les demandes et rend une réponse programmée.
- **Dépendances** : `rfd` 0.18 et `pollster` 1.0 entrent dans le `Cargo.toml` racine, et seulement dans les dépendances de `ortelia-ui-egui`. La règle des couches est respectée : la présentation ne connaît que `FileRequest`.

### D103. Emplacements dans l'état de session

- `SessionFile` gagne `sources: Vec<SourceSession { id, file: PathBuf }>`, avec `#[serde(default)]`. C'est une clé nouvelle et facultative : la version du format de session ne change pas, comme pour `containers`.
- À l'écriture, une source y figure si son emplacement existe et diffère de son `default_file`, en chemin absolu.
- `open_with_session` passe ces emplacements à `AppContext::open_with`. Les emplacements manquants (`missing_files()`) deviennent des avertissements de la barre, au texte `Message::SourceFileMissing { file, source }` de `ui.ftl`, à côté des avertissements de la configuration, et sont journalisés (`WARN`, chemin et identifiant).
- `AppState::open` (tests, captures, `table-bench`) n'en passe aucun.

### D104. Astérisque dans l'arbre

`AppState` tient, à chaque révision, la liste des objets qui tiennent la branche d'une source modifiée :
- la racine pour `/` ;
- l'objet de tête d'une référence simple ;
- le parent pour une liste.

La liste a au plus une entrée par source. `TreeRef::label(row)` préfixe `* ` au libellé quand l'objet de la ligne y figure. Le libellé n'est calculé que pour les lignes dessinées, et la recherche dans une liste de quelques objets est négligeable. Le préfixe est écrit dans le code, commun aux deux langues, comme l'astérisque du titre ; `CLAUDE.md` le mentionne avec les autres séparateurs.

### D105. Textes et exemples

- **Nouveaux messages de `ui.ftl`** :
  - libellés par défaut des cinq actions de source ;
  - boîte « Enregistrer les modifications ? » et son texte à paramètre `source` ;
  - titre « Ouverture du fichier impossible » ;
  - nom du filtre `Fichiers JSON` ;
  - avertissement du fichier disparu.
  
  Chacun entre dans `Message`, dans `Message::samples` et dans les deux catalogues.
- **`examples/annuaire/app.json`** : format 0.18, `_type_: "File"` pour sa source, sans autre changement. Son écran ne change pas, et ses captures restent identiques.
- **`examples/model-editor/app.json`** :
  - format 0.18 ; source `modele` de libellé `source.modele` ; actions `nouveau-modele` (Ctrl+N), `ouvrir-modele` (Ctrl+O), `recharger-modele`, `enregistrer-sous` (Ctrl+Shift+S), toutes de source `modele` ;
  - menu « Fichier » réécrit ;
  - libellés en français et en anglais.
  
  Les créations de l'arbre n'ont pas de raccourci : Ctrl+N est libre.

## Risks / Trade-offs

- **Lecture dans la boucle de l'interface** : ouvrir un fichier de plusieurs centaines de mégaoctets fige la fenêtre pendant la lecture. C'est le comportement de l'ouverture d'aujourd'hui, et les tâches de fond sont prévues plus tard.
- **Sources voisines rendues modifiées à tort** : le remplacement d'une branche rend non résolues les références des autres sources, puis la fin de la transaction les résout de nouveau. Le suivi des modifications ignore aujourd'hui les résolutions (`resolved`). Un test vérifie que relire les types de base ne rend pas modifiée la source `modele`.
- **Coût de la source déduite** pour une grande sélection dans une table : une remontée par objet et par image, réduite à une seule quand le conteneur est commun (D99).
- **Fermeture pendant `zenity`** : la demande est abandonnée, mais le processus `zenity` reste ouvert jusqu'à sa propre fermeture ; sa réponse est ignorée. C'est rare et sans perte de données.
- **Emplacement absolu dans la session** : une application déplacée garde, pour une source enregistrée ailleurs, un chemin absolu qui peut ne plus exister. Elle reprend alors son `file`, avec un avertissement.
- **Extension non imposée** : un nom saisi sans `.json` est écrit tel quel ; la boîte du système propose le filtre.
- **Échec d'Enregistrer sous** sur une source en échec : l'action n'y est pas proposée, au lieu d'écrire une branche vide par-dessus un fichier, ce qui s'écarte de la feuille de route (qui ne la désactivait que pour une source en lecture seule).
