# Développer Ortelia

Compiler, lancer, tester, mesurer. Les règles à respecter sont dans [`AGENTS.md`](../AGENTS.md), l'architecture dans [`architecture.md`](architecture.md).

## Le dépôt

| Chemin | Contenu |
|---|---|
| `crates/` | les crates, une par couche |
| `crates/ortelia-model/builtin/` | modèles inclus : métamodèle, `app.json`, problèmes |
| `crates/ortelia-service/builtin/` | application de design et bibliothèque d'icônes |
| `crates/ortelia-presentation/locales/` | textes d'Ortelia, en français et en anglais |
| `examples/` | applications d'exemple, pour les utilisateurs ; `annuaire` est ouverte par défaut |
| `test-data/` | applications et modèles figés, lus par les tests et les mesures |
| `schemas/` | JSON Schema générés de `app.json` et des `*.model.json` |
| `openspec/` | spécifications, et changements archivés |
| `tools/` | `check.sh` (toutes les vérifications), `launch.sh` (lancer) |
| `xtask/` | outil du dépôt, lancé par `cargo xtask` |

Les versions des dépendances ne s'écrivent que dans le `Cargo.toml` racine ; une crate les prend par `nom.workspace = true`. `unsafe_code` est interdit dans tout le workspace. Pour changer de version de Rust, modifier `rust-toolchain.toml` et `rust-version` dans un même commit.

## Compiler et lancer

```bash
tools/launch.sh                             # examples/annuaire
tools/launch.sh -- <chemin>                 # une autre application
tools/launch.sh -- --design <chemin>        # en mode design
tools/launch.sh --release -- <chemin>       # pour juger des performances
```

Sous Windows, ces scripts tournent dans WSL2 : `wsl -- bash -l tools/launch.sh`. Ils mettent les artefacts dans `~/target/ortelia`, bien plus rapide que `/mnt/c`. Ortelia se compile aussi directement sous Windows (`cargo build --release -p ortelia`), dans `target/`.

La ligne de commande est `ortelia [--design] [chemin]`. Le chemin est un dossier ou un fichier `app.json` ; un dossier sans `app.json` ouvre une application nouvelle.

Enregistrer réécrit les fichiers dans la forme d'Ortelia. Pour essayer sans toucher au dépôt, ouvrir une copie :

```bash
cp -r examples/annuaire ~/annuaire-copie && tools/launch.sh -- ~/annuaire-copie
```

## Vérifier

```bash
tools/check.sh
```

Le script lance ce que lance la CI : format, Clippy (Linux et cible Windows), tests, règle des couches, schémas, test de fumée. À passer avant de pousser. Il demande une fois :

```bash
rustup target add x86_64-pc-windows-msvc
sudo apt-get install mesa-vulkan-drivers zenity
```

`mesa-vulkan-drivers` fournit lavapipe, pour les captures d'images. `zenity` donne une boîte de choix de fichier dans WSL2, qui n'a pas de portail de bureau.

## Tests

| Niveau | Vérifie | Où |
|---|---|---|
| 1. Présentation | toute la logique d'affichage | tests d'`ortelia-presentation`, sans interface |
| 2. Interface | elle montre le view-model et émet les bonnes intentions | tests d'`ortelia-ui-egui` (egui_kittest), sans fenêtre |
| 3. Captures | le rendu, comparé à une image de référence | `src/tests/snapshot.rs` et `tests/snapshots/`, sous Linux |
| 4. Fumée | la vraie fenêtre s'ouvre sans erreur | `crates/ortelia/tests/smoke.rs` |
| 5. À la main | l'impression générale | `tools/launch.sh`, et Windows |

- Un comportement se teste au niveau le plus bas possible. Les tests de l'interface ne recalculent rien.
- Les tests d'un module sont à côté de lui (`<module>/tests.rs`). Ceux qui passent par toute l'application sont dans `src/tests/`, un fichier par sujet.
- Les tests ouvrent les applications par `AppState::open`, sans état de session ni langue du système. Ceux qui enregistrent travaillent sur une copie dans un dossier temporaire.
- Les applications lues par les tests sont dans `test-data/`, figé : changer un exemple de `examples/` ne casse aucun test. Une fonction nouvelle se teste sur une petite application écrite dans le test. Les exemples ont leur propre garde (`ortelia-service/src/app/tests/examples.rs`) : ils s'ouvrent sans avertissement ni problème.
- Le jalon du mode design (`preview/tests/milestone.rs`) refait l'annuaire depuis un dossier vide, dans l'ordre du [guide](guide-utilisation.md) : une étape changée se change des deux côtés.
- Le test de fumée est marqué `#[ignore]`, car il faut un affichage : `cargo test -p ortelia --test smoke -- --ignored`. Sous WSLg, il échoue parfois au démarrage pour une raison extérieure à Ortelia (erreur de winit, « Error dispatching event loop ») : comparer à `main`, puis relancer après `wsl --shutdown`.
- `tracing` retient l'intérêt de chaque point de journalisation : un test qui lit le journal passe par les aides de `test_support`, qui les mettent l'un après l'autre.

### Captures d'images

Elles rendent l'interface avec lavapipe (rendu logiciel de Mesa) et ne se comparent que sous Linux : l'anticrénelage diffère sous Windows et macOS. Le rendu est identique entre WSL2 et la CI tant que les deux ont la version de Mesa d'Ubuntu 26.04, d'où l'image fixée dans la CI.

```bash
UPDATE_SNAPSHOTS=1 cargo test -p ortelia-ui-egui      # remplace les références en échec
UPDATE_SNAPSHOTS=force cargo test -p ortelia-ui-egui  # toutes, après une montée de version d'egui
```

Regarder chaque nouvelle image avant de la versionner. Un échec écrit `<nom>.new.png` et `<nom>.diff.png`, ignorés par git ; dans la CI, `gh run download <id> -n snapshots-linux`. Si une capture n'échoue que d'un côté, comparer d'abord les versions de Mesa (`dpkg-query -W mesa-vulkan-drivers`). Les tolérances sont dans `kittest.toml`.

### Couverture

```bash
rustup component add llvm-tools && cargo install cargo-llvm-cov --locked   # une fois
cargo llvm-cov --workspace --locked --no-report
cargo llvm-cov report --json --summary-only --output-path ~/target/ortelia/coverage.json
cargo xtask coverage ~/target/ortelia/coverage.json                        # tableau par crate
cargo llvm-cov report --html                                               # détail par ligne
```

## Changer un format de fichier

Les types serde (`AppFile`, `ModelFile`) sont la définition des formats. Après une modification :

1. `cargo xtask gen-schemas` régénère `schemas/` ; les commentaires `///` de ces types y deviennent des descriptions, écrites pour l'utilisateur.
2. Reporter le changement dans le modèle qui décrit le format : `metamodel.model.json` ou `app.model.json`. Un test nomme ce qui manque.
3. Pour `app.json`, compléter l'application de design : libellé, descripteur, sélecteur. Des tests nomment les oublis.
4. Augmenter la version du format, dans le code et dans les fichiers du dépôt. Il n'y a pas de migration.

Les schémas sont associés aux fichiers par leur nom dans `.vscode/settings.json`. schemars n'est pas dans l'exécutable : ses dérivations sont derrière la feature `json-schema`, que seul `xtask` active.

## Ajouter un texte

- **Texte de l'interface** : un message dans `locales/fr/ui.ftl` et `locales/en/ui.ftl`, une variante de `Message` (module `texts`), un exemple dans `Message::samples`.
- **Erreur ou avertissement d'une couche basse** : une variante et son bras dans `user_message()`, un exemple dans les exemples de sa crate, et le message dans les deux langues (`config.ftl`, `model.ftl`, `data.ftl`, `system.ftl`).
- **Icône de la bibliothèque** : sa ligne dans `library.json` et son nom dans les deux `icons.ftl`.

Les tests de `texts` et d'`icon_names` nomment ce qui manque, mais ne voient pas une erreur sans exemple.

## Journal

Un fichier par jour (`ortelia.<AAAA-MM-JJ>.log`), sept au plus, dans `~/.local/state/ortelia/logs` sous Linux et `%LOCALAPPDATA%\ortelia\logs` sous Windows.

- `ORTELIA_LOG_DIR` change le dossier.
- `ORTELIA_LOG` règle le niveau : `debug`, ou par crate (`ortelia_service=trace`).

Les bibliothèques n'utilisent que les macros de `tracing` ; seul l'exécutable installe le journal. Les avertissements des bibliothèques tierces y sont relayés.

## Mesurer

Toujours en `--release`, avec des fichiers dans le système de fichiers Linux (`~`), jamais sous `/mnt/c`.

### Affichage : `table-bench`

```bash
cargo xtask gen-data --model annuaire --count 100000 --out ~/annuaire-100k
cargo run --release -p ortelia-presentation --example table-bench -- ~/annuaire-100k
```

Ordres de grandeur pour 100 000 personnes, dans WSL2 :

| Mesure | Temps | Seuil |
|---|---:|---:|
| tri de départ, sur deux colonnes | 43 ms | 200 ms |
| tri par une colonne | 8 ms | 200 ms |
| préparation du filtre, à la première frappe | 91 ms | 1 s |
| filtre | 2 ms | 200 ms |
| filtre d'une colonne, ouverture (100 000 valeurs différentes) | 32 ms | 200 ms |
| filtre d'une colonne, valeur cochée ou décochée | 4 ms | 200 ms |
| filtre préparé choisi | 2 ms | 200 ms |
| dépliage de l'arbre | 1 ms | 200 ms |
| dépliage de tout l'arbre | 4 ms | 200 ms |
| premier filtre de l'arbre | 23 ms | 1 s |
| filtre suivant | 6 ms | 200 ms |
| validation du document | 8 ms | 200 ms |
| table des problèmes, 100 000 lignes | 59 ms | 200 ms |
| icône de colonne avec `Unique` | 66 ms | 200 ms |
| style de ligne et de colonne avec `Unique` | 80 ms | 200 ms |
| styles des cellules de 50 lignes, pour une image | moins de 0,1 ms | |
| modification du document, la table étant cachée par un onglet | 13 ms | |
| style avec `Unique` dans un formulaire, première image après une modification | 7 ms | |
| le même, images suivantes | moins de 0,1 ms | |
| aperçu, changement de la configuration | 46 ms | 200 ms |
| aperçu, changement du modèle | 145 ms | 500 ms |
| écriture du fichier | 40 ms | 1 s |

### Stockage : `s1`

```bash
cargo xtask gen-data --size 500M --out ~/s1/reseau-500M.json
cargo run --release -p ortelia-service --example s1 -- all ~/s1/reseau-500M.json --only floor,store
```

L'exemple mesure le chargement, la mémoire, l'accès et la modification du Store. `--only floor,store` écarte le point de repère `serde_json::Value`, qui prend onze fois la taille du fichier en mémoire. Pour un fichier de 500 Mo : environ 3 s de lecture et 1,5 fois la taille du fichier en mémoire. Options de `gen-data` : `--seed`, `--text` (longueur des textes), `--late-type` (objets dont `_type_` n'est pas en tête).

## Taille de l'exécutable

La version Windows fait 22 Mo, celle de Linux 37 Mo avec ses symboles. Les tests n'y sont pas : ils sont compilés à part, par `#[cfg(test)]`. La CI affiche la taille des deux exécutables dans le résumé de l'exécution, et avertit au-delà d'une limite (`max_mb` dans `ci.yml`).

Parts mesurées sous Windows, à partir du plan de l'éditeur de liens (`/MAP`), avant le réglage de `panic` ci-dessous :

| Rôle | Part |
|---|---:|
| Ortelia | 31 % |
| carte graphique (wgpu, naga) | 24 % |
| egui, eframe et la fenêtre, dont 1,4 Mo de polices (1,7 Mo avec la police grasse des styles) | 19 % |
| dessin du texte | 10 % |
| expressions régulières | 6 % |
| SVG et images | 5 % |
| le reste | 5 % |

- **`panic = "abort"`**, dans `Cargo.toml`, retire un quart de la taille : le code et les tables qui libèrent la mémoire après une panique. Les conséquences sont dans les [limites connues](architecture.md#12-limites-connues).
- **Une bibliothèque nouvelle** se pèse avant d'être gardée : compiler avec et sans elle, en `--release`, et comparer. La CI ne compile pas les exécutables d'une pull request : pour les mesurer avant la fusion, la lancer à la demande sur la branche. Désactiver ses fonctions par défaut quand elles ne servent pas (`default-features = false`).
- **Autres réglages essayés** : `lto = "fat"` retire 1 Mo de plus et double le temps de compilation ; `opt-level = "s"` en retire encore 4,5, au risque de ralentir le programme (non mesuré). Ils ne sont pas retenus.

## Intégration continue

`.github/workflows/ci.yml`, à chaque poussée sur `main`, à chaque pull request et à la demande :

- **`checks`**, sous Linux et Windows : ce que fait `tools/check.sh`. Le test de fumée n'est pas bloquant sous Windows.
- **`coverage`** : couverture, dans le résumé de l'exécution et l'artefact `coverage-html`. Pas de seuil.
- **`binaries`**, hors pull requests : exécutables Linux et Windows en artefacts, gardés 30 jours (`gh run download <id>`), et leur taille dans le résumé.

## Bibliothèques retenues

| Besoin | Choix | Raison |
|---|---|---|
| Interface | egui, eframe | mode immédiat, léger, testable sans écran |
| Disposition | egui_tiles | séparations et onglets ; son glisser-déposer n'est pas utilisé |
| Courbes | egui_plot | axes, grille et tracé ; les bornes, les graduations et les gestes viennent d'Ortelia ; 0,2 Mo |
| Icônes | SVG, par usvg et egui_extras | nets à toute échelle, un fichier par icône |
| Boîte de fichier | rfd | boîte du système, aucun paquet à la compilation |
| Textes | Fluent | pluriels et paramètres, deux langues |
| Motifs | regex | temps linéaire garanti |
