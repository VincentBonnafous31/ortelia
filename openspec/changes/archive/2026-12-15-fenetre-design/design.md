# Conception : fenêtre de design

## Context

- **Une application par processus, aujourd'hui.**
  - L'exécutable ouvre une application par `AppState::open_with_session(chemin, langues)`, et `OrteliaApp` (`ortelia-ui-egui`) la dessine dans une fenêtre par `draw_main_window(ui, &state, layout)`.
  - L'ouverture passe par `AppContext::open(chemin)` (`ortelia-service`), qui lit sur le disque `app.json`, le modèle racine et ses imports (`read_model_file`, lecteur de `Model::load_from`), les sources (`read_to_string`) et les icônes (`icons.rs`, `fs::read`). Seul `ortelia:metamodel` est lu en mémoire (`metamodel::builtin`).
- **L'éditeur de modèles** est l'application 2, `examples/model-editor/` : `app.json` (format 0.25, source `modele` qui lit `../annuaire/annuaire.model.json`), `editor.model.json`, `base-types.json`, 19 icônes, et le métamodèle `metamodel.model.json`, inclus par `ortelia-model`. Ses sources `types-de-base` et `modeles-importes` sont en lecture seule.
- **L'essai `essai-fenetres`** (`docs/essais/fenetres.md`) a retenu une seconde fenêtre native par `Context::show_viewport_immediate`, dont la fermeture emprunte l'état de l'application. egui_kittest la dessine intégrée, en `egui::Window`.
- **Les identifiants d'egui sont globaux à un `Context`**, que les deux fenêtres partagent.
  - Une table s'appelle `Id::unique(("table", vue))` et un arbre `Id::unique(("tree", vue))`, or l'annuaire et l'éditeur ont chacun une vue `arbre`.
  - Les icônes sont enregistrées sous `bytes://ortelia/icon/<indice>.svg`, numérotées par application.

## Goals / Non-Goals

**Goals :**
- Inclure l'application de design dans l'exécutable, lue en mémoire.
- Entrer en mode design et en sortir sans redémarrer, et ouvrir directement en mode design.
- Éditer et enregistrer le modèle de l'application ouverte dans une seconde fenêtre.
- Garder l'application utilisable pendant ce temps.

**Non-Goals :**
- Reconstruire l'application quand ses modèles changent (`apercu-modele`).
- Créer une application dans un dossier vide (`nouvelle-application`).
- Éditer `app.json` (incrément 19).

## Decisions

### D197. Fichiers inclus sous des noms réservés `ortelia:design/…`

Les fichiers de l'application de design sont inclus par `include_str!` (textes) et `include_bytes!` (icônes) dans une table de `ortelia-service` (module `builtin`), indexée par leur nom réservé (`ortelia:design/app.json`, `ortelia:design/icons/classe.svg`…).

Le service lit tout fichier par le module `builtin` (`read`, `read_to_string`, et `open`, qui lit le disque en flux), qui renvoie les octets du fichier inclus pour un nom `ortelia:design/…` et lit le disque sinon. Il sert pour :
- `app.json` ;
- les modèles, par le lecteur passé à `Model::load_from` (`ortelia:metamodel` reste résolu par `ortelia-model`) ;
- les sources `File` ;
- les icônes.

Un nom relatif cité par un fichier inclus se résout à partir de `ortelia:design/`, comme un chemin relatif à partir du dossier de `app.json`. *Réalisé* : l'emplacement reste un `PathBuf` ; `Path::new("ortelia:design/app.json").parent().join(nom)` donne le nom inclus, que le module reconnaît après avoir ramené les `\` à `/`. Aucun type `Location` n'a été nécessaire.

Aucune écriture n'atteint un fichier inclus. Les sources qui en viennent sont en lecture seule (`types-de-base`), et la source `modele` reçoit toujours un fichier du disque. Une écriture vers un nom inclus serait une erreur de programmation : `fs::write_atomically` la refuse (`PermissionDenied`).

- **Pourquoi ce choix (votre choix A) :**
  - rien n'est écrit sur le disque de l'utilisateur ;
  - l'application de design n'a pas de version à garder à jour ;
  - les tests l'ouvrent sans copie ;
  - la règle prolonge `ortelia:metamodel`.
- **Alternative écartée :** extraire les fichiers dans un dossier de l'utilisateur au démarrage. Cela demande d'écrire, de garder à jour d'une version à l'autre et de protéger ce dossier.

### D198. Ressources dans les crates qui les incluent

- **Le métamodèle** passe à `crates/ortelia-model/builtin/metamodel.model.json`, à côté de `problems.model.json`.
- **L'application de design** passe à `crates/ortelia-service/builtin/design/` : `app.json`, `editor.model.json`, `base-types.json`, `icons/`.
- **`examples/model-editor/`** est supprimé. `tests/metamodel_schema.rs`, le test du format par défaut et le test de l'ordre des types de base suivent les fichiers.
- **`app.json` de l'application de design :**
  - sa source `modele` n'a plus de `file` (facultatif depuis le format 0.18) ;
  - son menu « Fichier » perd Nouveau modèle, Ouvrir un modèle… et Enregistrer sous… ;
  - le menu « Affichage » gagne l'action `ToggleDesign` ;
  - ses libellés et ses présentations ne changent pas.

### D199. Éditeur d'essai, derrière la feature `test-support`

*Réalisé autrement que prévu.* Le plan était un `app.json` versionné, `crates/ortelia-service/test-apps/editeur-essai/app.json`, qui aurait cité `ortelia:design/editor.model.json` comme modèle racine. C'est impossible : pour `ortelia-model`, tout nom `ortelia:` cité comme modèle est un modèle intégré (`ortelia:metamodel`), et un autre est refusé (`UnknownBuiltin`).

Le module `ortelia_service::test_apps` (feature `test-support`) écrit donc ses applications d'essai dans un dossier temporaire, à partir des fichiers inclus :
- `copy_model_editor(dossier)` écrit l'application de design (`dossier/model-editor/` : son `app.json`, dont la source `modele` lit `../annuaire/annuaire.model.json`, `editor.model.json`, `base-types.json`, `metamodel.model.json`, les icônes) et une copie du modèle de l'annuaire (`dossier/annuaire/annuaire.model.json`), aux places qu'avait `examples` ; elle remplace `ortelia_service::copy_model_editor` ;
- `copy_test_editor(dossier)` écrit de même l'éditeur d'essai, dont l'`app.json` (`test_editor_app()`) ajoute à celui de l'application de design les actions Nouveau modèle (Ctrl+N), Ouvrir un modèle… (Ctrl+O) et Enregistrer sous… (Ctrl+Maj+S), leurs libellés et leurs entrées de menu ;
- `design_text(nom)`, `model_editor_app()` et `metamodel_file()` donnent les textes et le chemin du métamodèle aux tests qui écrivent leurs propres variantes.

Les tests des actions de source, de la boîte de choix de fichier et des textes de ces boîtes ouvrent l'éditeur d'essai. Une aide de la présentation, `AppState::open_design_on(modèle)`, ouvre l'application de design seule sur un fichier de modèle, pour les tests qui ne regardent qu'elle.

### D200. Ouvrir l'application de design sur un modèle

`AppContext::open_design(modèle: &Path)` ouvre `ortelia:design/app.json` avec, pour la source `modele`, l'emplacement donné (`open_with`). La source `modeles-importes` suit cette source, et ses imports relatifs se résolvent à partir du dossier du modèle (incrément 16).

Le modèle racine de l'application est `model.file`, résolu à partir de son `app.json`. S'il est un nom réservé, il n'y a pas de fichier à éditer, et `ToggleDesign` est grisée.

L'application de design n'a pas d'état de session à elle : sa disposition repart de son `app.json` à chaque entrée en mode design. Seule la taille de sa fenêtre est gardée (D205).

### D201. L'application de design tenue par la présentation (module `design`)

`AppState` tient `design: Option<Box<DesignSession>>` : l'`AppState` de l'application de design et l'état de sa fermeture en cours. La coordination est ainsi testée sans interface, et l'interface n'a qu'un état à lire.

- **Intentions :** celles de la fenêtre de design sont enveloppées, `Intent::Design(Box<Intent>)`, et `AppState::dispatch` les passe à l'application de design. `Intent::ToggleDesign` et `Intent::CloseDesign` (sa croix) sont traitées par l'application.
- **Lecture par l'interface :** `AppState::design()` donne `Option<&AppState>`, que l'interface dessine comme la fenêtre principale.
- **Préparation :** `AppState::prepare` prépare aussi l'application de design.
- **Langue :** `SetLanguage` est relayée à l'application de design quand elle offre la langue (D204).

**Pourquoi l'application tient l'éditeur.** La fermeture de la fenêtre principale doit consulter les deux états, et la sortie du mode design se décide côté application. Un troisième objet au-dessus des deux `AppState` doublerait l'interface publique : tout l'existant lit un seul `AppState`.

### D202. Action de la fenêtre `ToggleDesign`, format 0.26

`ActionDef::ToggleDesign { id, label, shortcut }` est une action de la fenêtre, comme `SaveAll` et `Quit` : ni sélection ni source.
- **Barre par défaut :** elle l'ajoute dans « Affichage », avant « Langue », avec le raccourci Ctrl+Shift+D, qui entre dans la vérification de l'unicité des raccourcis de la fenêtre.
- **Entrée de menu :** le modèle de menu (`MenuNode`) gagne un état coché pour une action à bascule (`checked`), dessiné par un `egui::Checkbox` dont le texte porte le raccourci en texte atténué.
- **Applicabilité :** elle s'applique quand l'application est ouverte et que son modèle racine n'est pas un nom réservé.
- **Format :** `app.json` passe à 0.26, et le schéma est régénéré.

### D203. Fenêtre de design dans l'interface

Dans `OrteliaApp::ui`, après la fenêtre principale, quand `state.design()` existe :
- **Dessin :** `ctx.show_viewport_immediate(ViewportId::from_hash_of("ortelia-design"), builder, |ui, class| ..)` dessine le contenu par la même fonction que la fenêtre principale, avec un `layout` d'egui_tiles à lui, construit à l'entrée en mode design. Les intentions rendues sont enveloppées dans `Intent::Design`.
- **Fenêtre :** le `ViewportBuilder` porte le titre (titre de l'application, une espace, puis `— Design`) et la taille gardée, ainsi que la position gardée si elle est connue.
- **Fermeture :** la demande de fermeture se lit dans le `ViewportInfo` de la fenêtre de design et devient `Intent::CloseDesign`.
- **Clavier :** les raccourcis se lisent dans le `ctx.input` de chaque fenêtre, qui ne reçoit que les touches de son focus.
- **Identifiants :** le contenu de la fenêtre de design est dessiné dans `ui.push_id("ortelia design", ..)`, et les identifiants globaux (`Id::unique`) des tables, arbres, boîtes et tuiles passent par le module `scope` de l'interface : la portée de l'application dessinée, écrite dans la mémoire temporaire d'egui avant son dessin, sale l'identifiant de la fenêtre de design. Ceux de l'application ne changent pas. Ainsi la vue `arbre` de l'éditeur ne partage pas l'état de celle de l'annuaire.
- **Icônes :** l'URI d'une icône de la fenêtre de design devient `bytes://ortelia/design/icon/<indice>.svg` ; celle de l'application reste `bytes://ortelia/icon/<indice>.svg`.
- **Dessin intégré (tests) :** quand egui dessine la fenêtre de design dans la principale (`ViewportClass::EmbeddedWindow`), ni la demande de fermeture ni la taille ne sont lues : ce seraient celles de la fenêtre principale.
- **Boîte de choix de fichier :** elle est attachée à la fenêtre qui la demande. Dans ce changement, la fenêtre de design n'en demande pas, puisqu'il n'y a pas d'Enregistrer sous….

### D204. Sortie du mode design, fermeture et langue

- **Sortie :** `ToggleDesign` en mode design, ou `CloseDesign`, demande la sortie. Sans modification des modèles, l'application de design est libérée. Sinon, l'application de design montre sa boîte « Modifications non enregistrées », celle de sa propre fermeture (*réalisé* : la sortie est la fermeture de l'application de design, `RequestClose` qui lui est passé ; le plan nommait la boîte des actions de source), et sa réponse décide :
  - Enregistrer écrit puis sort ;
  - Ne pas enregistrer sort ;
  - Annuler reste.
- **Fermeture de la fenêtre principale :** `RequestClose` consulte d'abord l'application de design. Si elle a des modifications, sa boîte « Modifications non enregistrées » s'ouvre. Ensuite seulement vient la boîte des données de l'application, s'il y a lieu. Un Annuler à l'une ou l'autre arrête la fermeture. L'application de design est gardée jusqu'à la réponse sur les données, et n'accepte rien pendant cette boîte : Annuler la rend telle quelle, modifications comprises. La fenêtre qui pose une question passe au premier plan.
- **Langue :** à l'entrée en mode design, l'application de design s'ouvre dans la langue courante de l'application si elle l'offre (`fr`, `en`). Sinon, elle applique sa règle de démarrage, avec les langues du système passées à l'ouverture de l'application. Elle suit ensuite chaque `SetLanguage` de l'application qu'elle offre.

### D205. Taille de la fenêtre de design dans l'état de session

Le fichier d'état gagne `design: Option<DesignWindowSession>` (`width`, `height`, `x` et `y` facultatifs) ; la présentation garde la dernière géométrie reçue (`DesignWindow`, `Intent::DesignWindowChanged`) et la donne à l'ouverture (`AppState::design_window`).
- **Lecture :** l'interface la lit dans le `ViewportInfo` de la fenêtre de design et la passe par une intention, comme la taille de la fenêtre principale (`WindowResized`).
- **Valeurs gardées :** celles d'un zoom de 1, telles que reçues ; les bornes de taille ne s'appliquent qu'à l'ouverture.
- **Restauration :** elle est rendue au `ViewportBuilder` à l'entrée suivante, divisée par le zoom courant. Une position dont la barre de titre ne serait visible sur aucun moniteur (moniteur débranché) est ignorée.
- **Pas de position sous Wayland :** le système ne la donne pas, et elle n'est pas écrite.
- **Mode design :** il n'est jamais enregistré.

### D206. Option `--design`

La ligne de commande de `ortelia` reconnaît `--design`, avant ou après le chemin. L'exécutable ouvre l'application puis envoie `Intent::ToggleDesign` avant la première image. Si l'application ne s'ouvre pas, ou si son modèle racine est réservé, l'intention est sans effet, et un avertissement le dit dans le journal. `tools/launch.sh -- --design examples/annuaire` lance l'éditeur sur l'annuaire.

### D207. Textes

`ui.ftl` gagne deux messages :
- `action-toggle-design` : `Mode design` ; `Design mode` ;
- `design-title` : `{ $title } — Design`, dans les deux langues.

Ils s'ajoutent à l'enum `Message` et à `Message::samples`.

## Risks / Trade-offs

- **Identifiants d'egui partagés entre les fenêtres.** Mitigation : D203, un test du module `scope`, et un test qui ouvre l'annuaire en mode design, clique une ligne de l'arbre de l'éditeur (vue `arbre`, comme celle de l'annuaire), et vérifie que seul le formulaire de l'éditeur montre l'objet.
- **Raccourcis dans les tests.** Dessinées intégrées, les deux fenêtres lisent les mêmes touches : un test egui_kittest ne peut pas vérifier Ctrl+S dans une seule d'entre elles. Les tests de la présentation le vérifient par l'intention enveloppée.
- **Grand nombre de tests déplacés.** 26 fichiers citent `examples/model-editor`. Mitigation : les aides de D199, puis une passe mécanique. Les captures de l'éditeur doivent rester identiques au pixel près, ce qui vérifie que l'éditeur inclus est le même.
- **Spécifications réécrites.** Environ 70 exigences citent le dossier ou les actions de source de l'éditeur. Leurs deltas ne changent que les chemins et le nom de l'application qu'elles ouvrent. Un « éditeur d'essai » qui garderait les actions de source pourrait diverger de l'éditeur inclus ; mitigation : il cite les mêmes fichiers inclus, et seuls ses menus diffèrent.
- **Deux applications préparées à chaque image.** `prepare` est déjà sans effet quand rien n'a changé ; la fenêtre de design n'ajoute que son propre dessin.
- **Instabilité de WSLg.** Elle ne vient pas des fenêtres multiples (`docs/essais/fenetres.md`). Windows fait foi pour le test manuel.
- **Modèle enregistré sans aperçu.** Jusqu'à `apercu-modele`, une classe ajoutée ne se voit dans l'application qu'à sa réouverture. C'est accepté ; la proposition le dit.
