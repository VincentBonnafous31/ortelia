# Conception : enregistrement des données

## Context

- **Lecture** (`ortelia-service`, module `json`) : un lecteur en flux, chaîne de `DeserializeSeed` serde qui appelle le constructeur (`Builder`) au fil du fichier, avec la correspondance identité. Les valeurs texte sont converties par `Builder::set_text` : date `jiff::civil::Date` (`AAAA-MM-JJ`), date-heure `jiff::Timestamp` (RFC 3339 avec décalage), littéral par son nom.
- **Document** (`ortelia-model`) : seul à modifier le Store (D31). Chaque transaction reçoit une révision ; `Document::changes_since(revision)` rend les transactions suivantes, avec leurs `Change` (`Set`, `Created`, `Deleted`, `Replaced`), chacun nommant un objet, son parent ou sa branche (`Target`).
- **Sources** (`ortelia-service`, `AppContext`) : chaque `SourceState` a son fichier, sa branche (`Target`) et son état ; `SourceStatus::Loaded { integrated_at, diagnostics, diagnostic_count }` retient la révision de l'intégration.
- **État de session** (`ortelia-presentation`, module `session`) : déjà écrit par un fichier temporaire du même dossier (`<fichier>.<pid>.tmp`) renommé ensuite (`std::fs::rename`, qui remplace la cible d'un coup sous Linux comme sous Windows).
- **Fermeture** (`ortelia-ui-egui`) : `Intent::Quit` met `quit_requested` ; l'interface envoie alors `ViewportCommand::Close`. Le bouton de fermeture du système ferme directement ; `on_exit` enregistre l'état de session.
- **Titre** : `WindowViewModel::title`, recalculé au changement de langue ; l'interface envoie `ViewportCommand::Title` une fois par changement (`TitleTracker`).
- Bibliothèques, vérifiées dans leurs sources : serde_json 1.0.154 (`Serializer::with_formatter`, `ser::PrettyFormatter::with_indent`), egui 0.37.0 (`ViewportInfo::close_requested`, `ViewportCommand::CancelClose`, `KeyboardShortcut::new`, `InputState::consume_shortcut`, `Button::shortcut_text`).

## Goals / Non-Goals

**Goals :**
- écrire une source JSON relue à l'identique, en flux, sans jamais tronquer le fichier ;
- n'écrire que les sources modifiées, jamais une source qui n'a pas été lue ;
- prévenir à la fermeture d'une application modifiée ;
- toute la logique (sources à écrire, état modifié, enchaînement des boîtes) dans la présentation et le service, testée sans interface.

**Non-Goals :** voir « Hors périmètre » de la proposition (Enregistrer sous, undo, écriture en tâche de fond, mise en page d'origine, autres formats).

## Decisions

### 1. Un écrivain JSON qui parcourt le Store (`ortelia-service`, module `json`)

`write_json(writer: impl Write, store: &Store, model: &Model, branch: Branch) -> io::Result<()>`, où la branche est la liste des objets de la source (ou l'objet unique) et la classe déclarée de sa référence. Il enveloppe le `Write` dans un `BufWriter` de 64 Kio (le même tampon que la lecture), puis sérialise avec `serde_json::Serializer::with_formatter(writer, PrettyFormatter::with_indent(b"  "))`.

Le parcours est un ensemble de petites structures qui implémentent `serde::Serialize` en empruntant le Store : `ObjectList` (une liste), `ObjectRef` (un objet, sa classe déclarée), `ValueRef` (une valeur). serde_json appelle `serialize` au fur et à mesure : c'est l'inverse des `DeserializeSeed` de la lecture, comme un visiteur qui écrit (en Java, un `JsonGenerator` piloté par un parcours de l'arbre). Aucun `serde_json::Value` n'est construit : un fichier de 500 Mo n'est jamais en mémoire.

- **Ordre des clés** : `_type_` d'abord si la classe déclarée a des sous-classes (même règle que la lecture : `Model` sait si une classe a des sous-classes), puis les attributs, puis les références de contenance, en remontant la chaîne des classes mères de la plus haute à la classe concrète. `serialize_map(None)` : le nombre de clés n'est pas compté d'avance (les valeurs absentes sont sautées).
- **Valeurs** : `Value::Int` → `serialize_i64`, `Float` → `serialize_f64` (serde_json écrit le plus court texte qui redonne le même `f64`, par l'algorithme ryu), `Bool`, `Str`, `Date` → `date.to_string()` (`AAAA-MM-JJ` par `Display` de jiff), `DateTime` → `timestamp.to_string()` (RFC 3339 en UTC, `Z`, fractions de seconde seulement si elles existent), `Enum` → nom du littéral. `Value::Unset` : clé omise. Un décimal non fini (NaN, infini) n'existe pas en JSON : serde_json écrirait `null` ; le Store n'en contient pas depuis la lecture, mais une valeur saisie pourrait l'être (`ValueFormat::read` refuse `NaN` : à vérifier par un test), et la relecture d'un `null` donne une valeur absente, ce qui est acceptable.
- **Liste vide, référence simple vide** : clé omise. La lecture traite une clé absente comme une liste vide.
- **Valeur par défaut** (`defaultValue` du modèle) : l'écrivain écrit ce que le Store contient. Si le Store rend la valeur par défaut pour un attribut jamais donné, la relecture d'un fichier qui l'écrit redonne la même valeur : la relecture reste identique.

L'écrivain ne passe que par l'API publique du Store et du modèle, comme le lecteur : un futur format d'écriture en plugin aura le même chemin.

*Écarté* : construire un `serde_json::Value` puis `to_writer_pretty` (un arbre complet en mémoire, plusieurs fois la taille du fichier) ; écrire le texte à la main (échappement des chaînes, format des nombres : serde_json le fait déjà).

### 2. Écriture par fichier temporaire, mise en commun (`ortelia-service`)

La fonction de l'état de session qui écrit par un fichier temporaire renommé descend dans `ortelia-service` (module `fs`, `write_atomically(path, |writer| ...)`), et `session` l'utilise. Elle crée `<fichier>.<pid>.tmp` dans le même dossier (un `rename` entre deux dossiers d'un même disque est atomique ; entre deux disques, il échoue), y écrit, appelle `sync_all`, puis renomme. En cas d'échec, elle supprime le temporaire et rend l'erreur ; le fichier d'origine n'a pas été ouvert en écriture.

Les droits du fichier d'origine ne sont pas recopiés sur le temporaire : sous Linux il prend les droits par défaut (umask), ce qui suffit pour un fichier de données de l'utilisateur.

### 3. Révision enregistrée de chaque source (`ortelia-service`, `AppContext`)

`SourceStatus::Loaded` garde `integrated_at`, et gagne `saved_at: u64`, égal à `integrated_at` à l'ouverture. Une source est **modifiée** si une transaction de `changes_since(saved_at)` touche sa branche :
- `Set { obj }` et `Created { parent }` : l'objet (ou son parent) est dans la branche si, en remontant ses conteneurs (`Store::container`), on atteint la branche (`Target::Reference { parent, reference }`, ou la racine pour `Target::Root`) ;
- `Deleted { parent }` : même test sur le parent, toujours vivant ;
- `Replaced { target }` : la branche elle-même, ou une branche qu'elle contient.

Un objet mort depuis (`Set` puis `Deleted`) : son changement compte par la suppression qui suit. Le test d'un `Set` sur un objet mort (`Store::is_alive` faux) est ignoré.

Le coût est proportionnel aux transactions depuis le dernier enregistrement, et une transaction d'Appliquer ne touche que quelques attributs ; la profondeur des conteneurs est celle du modèle (2 pour l'annuaire). La présentation le demande au plus une fois par image, pour le titre et le menu : elle garde le résultat avec la révision à laquelle il a été calculé, et ne le recalcule que si la révision a changé. *Écarté* : un drapeau « modifié » posé par chaque transaction (il faudrait l'effacer par source à l'enregistrement, et l'interface ne voit pas les branches) ; comparer le document au fichier (une relecture complète).

`AppContext::modified_sources() -> Vec<usize>` rend les indices des sources chargées et modifiées, dans l'ordre de `sources` ; `AppContext::save(index) -> Result<usize, SaveError>` écrit une source et rend son nombre d'objets. Après une écriture réussie : `saved_at` = révision courante. Les diagnostics restent : ce sont des attributs obligatoires absents, qui manquent toujours dans le fichier écrit. Une valeur refusée à la lecture (type, clé inconnue) fait échouer toute la source : aucune valeur lue n'est donc absente du document d'une source chargée, et l'écriture ne perd rien. `SaveError` donne le fichier, le genre de l'erreur système (`io::ErrorKind`) et son texte, et implémente `ToUserMessage` par `file_line(file, io_message(kind, message))`, comme les erreurs de lecture : aucun nouveau message système n'est nécessaire.

Une source en échec (`SourceStatus::Failed`) n'est jamais dans `modified_sources`.

### 4. Enchaînement dans la présentation (`ortelia-presentation`)

Nouvelles intentions : `Intent::Save`, `Intent::RequestClose`, et les réponses de la boîte de la fermeture `Intent::SaveAndClose`, et `Intent::Quit` pour Ne pas enregistrer (Annuler de la fermeture passe par `CloseDialog`).

Nouveaux genres de boîte (`DialogKind`), stockés comme ceux qui existent : `SaveFailed` (lignes rendues comme celles d'une source en échec, gardées dans `save_errors`), `UnsavedChanges`. `UnsavedChanges` se ferme par Échap (`CloseDialog` les accepte) ; `SaveFailed` par Fermer ou Échap.

Déroulement de `save(close_after)` :
1. sources modifiées vides : rien (et si `close_after`, quitter) ;
2. écrire chaque source modifiée, dans l'ordre ; journaliser ; rassembler les erreurs ;
3. erreurs : ouvrir `SaveFailed` (la fenêtre reste ouverte même si `close_after`) ; sinon, si `close_after`, quitter.

`RequestClose` : sans modification, `quit_requested = true` ; sinon ouvrir `UnsavedChanges`. `Intent::Quit` garde son sens actuel (quitter sans question) pour le bouton de la boîte d'une ouverture en échec.

Le titre de la langue courante est gardé à part (`OpenedApp::title`) ; `WindowViewModel::title` est ce titre précédé de `*` quand l'application est modifiée, recalculé quand l'état modifié ou la langue change. L'interface compare déjà le titre à celui qu'elle a envoyé : l'astérisque passe par le même chemin, une commande par changement.

Le menu « Fichier » rejoint le view-model du menu (`MenuViewModel`), avant « Affichage », avec ses entrées, leur état grisé et leurs intentions ; le texte du raccourci (`Ctrl+S`) est donné par la présentation, commun aux deux langues.

### 5. Fermeture interceptée (`ortelia-ui-egui`)

À chaque image, avant de dessiner : si `ctx.input(|i| i.viewport().close_requested())` et que la fermeture ne vient pas de l'interface elle-même (`close_sent` faux), alors si l'application est modifiée, envoyer `ViewportCommand::CancelClose` et émettre `RequestClose` ; sinon laisser fermer. Quand la présentation demande de quitter, l'interface envoie `ViewportCommand::Close` et pose `close_sent` : la demande de fermeture qui revient alors n'est plus annulée. `on_exit` ne change pas : il n'est appelé que si la fenêtre se ferme vraiment, et l'état de session s'enregistre comme avant.

Ctrl+S : `ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::S)))`, lu une fois par image hors du menu, et seulement si « Enregistrer » est actif ; `COMMAND` vaut Ctrl sous Windows et Linux.

Dans les tests egui_kittest, la demande de fermeture du système s'injecte par l'événement de viewport de l'entrée brute (`RawInput::viewports`, `ViewportEvent::Close`), et les commandes envoyées se lisent dans `harness.output().viewport_output`, comme pour le titre.

### 6. Où vont les nouveaux textes

`locales/{fr,en}/ui.ftl` : `menu-file`, `dialog-save-failed`, `dialog-unsaved-changes`, `dialog-unsaved-changes-text`, `button-save`, `button-dont-save`. `Annuler`, `Fermer` et `Quitter` existent déjà (`button-cancel`, `button-close`, `button-quit`) ; l'entrée « Enregistrer » du menu reprend `button-save`, et « Quitter » `button-quit`. Chacun dans l'enum `Message` et `Message::samples`.

## Risks / Trade-offs

- **Mise en page d'origine perdue** → premier enregistrement d'un fichier écrit à la main : la forme change (une clé par ligne, ordre du modèle). Décision de l'utilisateur ; le fichier reste lisible et stable d'un enregistrement à l'autre, ce qui donne des différences git propres ensuite.
- **Écriture longue dans le thread de l'interface** → un fichier de 500 Mo prendrait quelques secondes, fenêtre figée. Accepté pour l'annuaire (100 000 personnes : mesure attendue sous une seconde en release, par `table-bench`) ; l'écriture en tâche de fond viendra avec la lecture en tâche de fond, qui a le même besoin.
- **Fichier modifié par un autre programme pendant la session** → écrasé sans avertissement. Hors périmètre ; la date de modification lue à l'ouverture permettra de le détecter plus tard.
- **Fermeture interceptée sous Wayland/WSLg** → `CancelClose` est pris en charge par winit sur toutes les plateformes visées ; le test manuel le vérifie sous WSLg et sous Windows.
- **Droits du fichier et liens** → le fichier temporaire reçoit les droits du fichier remplacé, un lien symbolique est suivi jusqu'à sa cible, et un fichier en lecture seule est refusé partout (Linux le remplacerait sinon). Sous Linux, le dossier est synchronisé après le renommage.
- **Valeur que la lecture refuserait** (référence simple sans objet, nombre non fini, littéral hors de son énumération) → l'écriture échoue et le fichier reste intact, plutôt que d'écrire `null`.

## Migration Plan

Aucune migration : `app.json` ne change pas de format. Le premier enregistrement de `examples/annuaire/personnes.json` par `/lancer` changerait sa mise en page : les tests et les essais manuels travaillent sur une copie dans un dossier temporaire. Le fichier d'exemple du dépôt est réécrit une fois dans la forme d'Ortelia, pour qu'un enregistrement fait par erreur ne donne pas de différence de mise en page.

## Open Questions

Aucune. Les décisions de l'utilisateur : astérisque devant le titre, forme indentée une clé par ligne. La boîte de confirmation prévue d'abord pour une source lue avec des diagnostics a été retirée pendant la réalisation : les diagnostics ne sont que des attributs obligatoires absents, et l'écriture ne perd rien.
