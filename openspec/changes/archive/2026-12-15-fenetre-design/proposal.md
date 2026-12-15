# Proposition : fenêtre de design

## Why

L'application 3 refait l'annuaire en mode design : l'ingénieur métier construit son application dans Ortelia, sans éditer de fichier à la main. Le premier pas (incrément 17, `docs/feuille-de-route-annuaire-design.md`) est d'ouvrir, à côté de l'application, une fenêtre de design qui édite ses modèles. L'éditeur de modèles existe (application 2) et charge déjà le modèle racine et ses imports (incrément 16), mais il n'est qu'un exemple du dépôt, lu sur le disque, et ne s'ouvre que seul. L'essai `essai-fenetres` a validé une seconde fenêtre native, dessinée par `show_viewport_immediate`.

## What Changes

- **Application de design incluse dans l'exécutable.** Les fichiers de l'éditeur (`app.json`, `editor.model.json`, `base-types.json`, icônes) quittent `examples/model-editor/` pour `crates/ortelia-service/builtin/design/`. Ils sont inclus par `include_str!` / `include_bytes!` et lus en mémoire sous des noms réservés (`ortelia:design/app.json`…), en un seul point de lecture du service, comme `ortelia:metamodel`. Le métamodèle passe à `crates/ortelia-model/builtin/metamodel.model.json`, à côté du modèle des problèmes. `examples/model-editor/` est supprimé ; l'application 2 n'est plus un exemple à part.
- **Éditeur inclus ouvert sur le modèle de l'application.**
  - Sa source `modele` n'a pas de fichier ; elle lit le modèle racine de l'application ouverte (`model.file`, par `AppContext::open_with`), et la source `modeles-importes` ses imports.
  - Son menu « Fichier » garde Enregistrer, Recharger le modèle et Quitter ; Nouveau modèle, Ouvrir un modèle… et Enregistrer sous… en sont retirés.
- **Mode design.**
  - Une action de la fenêtre `ToggleDesign` entre en mode design et en sort ; la barre par défaut l'ajoute dans « Affichage » (case « Mode design », Ctrl+Maj+D). `app.json` passe au format 0.26.
  - L'option `ortelia --design [chemin]` ouvre directement en mode design.
  - En mode design, l'éditeur inclus est dessiné dans une seconde fenêtre native (`show_viewport_immediate`), au titre de l'application suivi de « — Design ». La fermer, par sa croix ou par la bascule, fait sortir du mode design, après la boîte « Modifications non enregistrées » de l'éditeur si ses modèles sont modifiés.
  - La bascule est grisée quand le modèle racine de l'application est un nom réservé.
- **Deux applications dans un processus.** `OrteliaApp` garde l'état de l'application et, en mode design, celui de l'éditeur. Un nouveau module `design` de `ortelia-presentation`, testé sans interface, coordonne :
  - l'ouverture de l'éditeur sur le modèle et sa langue (celle de l'application si l'éditeur l'offre) ;
  - la sortie du mode design ;
  - la fermeture de la fenêtre principale, qui demande d'abord pour les modèles, puis pour les données.
- **Pendant le mode design.**
  - Les données de l'application restent modifiables, et chaque fenêtre lit son propre clavier : Ctrl+S enregistre les modèles dans la fenêtre de design, les données dans la fenêtre principale.
  - Enregistrer les modèles ne reconstruit pas encore l'application : c'est le changement suivant, `apercu-modele`.
- **État de session.** Il garde la taille de la fenêtre de design et, quand le système la donne, sa position ; le mode design lui-même n'est pas retenu.
- **Tests.** Ceux qui ouvraient `examples/model-editor` passent par une aide qui ouvre l'éditeur inclus sur un modèle donné. Les tests des actions de source qui passaient par l'éditeur ont leur propre `app.json`. Une capture montre la fenêtre de design, intégrée à la fenêtre principale par egui_kittest.

## Capabilities

### New Capabilities

- `design-mode` : application de design incluse et lue en mémoire, mode design (bascule, option de lancement), fenêtre de design, deux applications dans un processus, fermeture, clavier, langue et taille de la fenêtre de design.

### Modified Capabilities

- `app-config` : action de la fenêtre `ToggleDesign`, format 0.26.
- `menus` : case « Mode design » dans la barre par défaut.
- `app-launch` : option `--design`.
- `session-state` : taille et position de la fenêtre de design.
- `unsaved-changes` : fermeture de la fenêtre principale en mode design.
- `model-editor` : éditeur inclus ouvert sur le modèle de l'application ; menu « Fichier » réduit ; plus d'actions de source.
- `metamodel` : emplacement du métamodèle intégré.
- `ui-texts` : textes du mode design.
- `ui-snapshots` : capture de la fenêtre de design.

## Impact

- `ortelia-model` : `builtin/metamodel.model.json` (déplacé), inclusion et tests qui le citaient.
- `ortelia-config` : action `ToggleDesign`, format 0.26, schéma régénéré (`cargo xtask gen-schemas`).
- `ortelia-service` : `builtin/design/` (déplacé), lecture des noms réservés `ortelia:design/…` (application, modèles, sources, icônes), ouverture de l'application de design sur un modèle donné ; `copy_model_editor` remplacé.
- `ortelia-presentation` : module `design`, deux états coordonnés, textes Fluent (`Mode design`, suffixe du titre).
- `ortelia-ui-egui` : seconde fenêtre, clavier par fenêtre, fermeture ; `ortelia` : option `--design`.
- Tests : 26 fichiers citent `examples/model-editor` ; les captures de l'éditeur devraient rester identiques.
- Documents : `CLAUDE.md`, `docs/feuille-de-route-annuaire-design.md`, `docs/feuille-de-route-editeur-modeles.md`, `docs/architecture-couches.md`, `tools/launch.sh` (`/lancer -- --design examples/annuaire`) ; les chemins `examples/model-editor/…` des spécifications principales remplacés à l'archivage.

**Hors périmètre** :
- la reconstruction de l'application à chaque modification et la conversion de ses données : `apercu-modele` ;
- l'ouverture d'un dossier vide : `nouvelle-application` ;
- l'édition de `app.json` : incrément 19.
