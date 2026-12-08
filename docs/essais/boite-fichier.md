# Essai : boîte de choix de fichier native

Résultats de l'essai du changement OpenSpec `essai-boite-fichier`, troisième changement de l'incrément 12 (`docs/feuille-de-route-editeur-modeles.md`). Il s'agissait de vérifier, avant le changement `sources`, que la boîte de choix de fichier du système (crate `rfd`) s'ouvre là où Ortelia tourne, ce qu'elle demande à la compilation et à l'exécution, et comment l'appeler depuis egui.

## Conditions

| | |
|---|---|
| Date | 2026-12-08 |
| Code | branche `essai-boite-fichier`, exemple jetable `crates/ortelia-ui-egui/examples/file_dialog.rs` (retiré après l'essai) |
| Bibliothèques | rfd 0.18.0 (features par défaut : `xdg-portal`, `wayland`), pollster 1.0.3, eframe 0.37.0 (winit 0.30.13) |
| Environnements | Windows 11 (compilation native) ; WSL2, Ubuntu 26.04, WSLg (Wayland) ; le bac à sable Windows n'a pas été essayé, à la demande du porteur du projet |
| Programme d'essai | une fenêtre eframe : « Ouvrir » et « Enregistrer sous », chacun en appel synchrone (`FileDialog`) et asynchrone (`AsyncFileDialog` attendu sur un autre fil par `pollster::block_on`), boîte attachée ou non à la fenêtre (`set_parent(frame)`), filtres « Modèles » (`model.json`) et « JSON » (`json`), dossier de départ, nom de départ `nouveau.model.json` pour l'enregistrement, dernier résultat, compteur d'images, bouton « Clic » |

## Compilation et dépendances

| Critère | Résultat |
|---|---|
| Crates nouvelles dans `Cargo.lock` | deux : `rfd` et `objc2-uniform-type-identifiers` (macOS seulement, jamais compilée ici) |
| Crates en double | aucune nouvelle : les crates Wayland (`wayland-backend`, `wayland-client`, `wayland-protocols`) et `raw-window-handle` 0.6 sont celles de winit, `pollster` 1.0.3 était déjà dans `Cargo.lock` |
| Dépendances de `rfd`, Linux | `libc`, `log`, `percent-encoding`, `pollster`, `raw-window-handle`, crates Wayland |
| Dépendances de `rfd`, Windows | `log`, `raw-window-handle`, `windows-sys` 0.61 |
| Paquets système à la compilation | aucun : l'exemple n'est lié qu'à `libgcc_s`, `libm` et `libc`. `rfd` charge `libdbus-1.so.3` à l'exécution (`dlopen`), sans en-tête ni lien à la compilation ; la CI n'a rien à installer |
| Compilation et Clippy | sans erreur ni avertissement dans WSL2, sous Windows natif et pour la cible `x86_64-pc-windows-msvc` ; règle des couches respectée |

## Fonctionnement sous Linux

D'après les sources de `rfd` 0.18.0 (`src/backend/xdg_desktop_portal.rs`, `src/backend/xdg_desktop_portal/portal/libdbus.rs`) :
1. `rfd` charge `libdbus-1.so.3` et demande au portail du bureau (`org.freedesktop.portal.FileChooser`, sur le bus de session) d'ouvrir sa boîte : celle de GNOME ou de KDE selon le bureau ;
2. sans portail, il lance `zenity` (« Using zenity fallback », au niveau `warn` de la crate `log`) ;
3. sans `zenity` non plus, il écrit l'erreur au niveau `error` de la crate `log` et rend `None`, **comme une annulation**.

## Résultats

| Environnement | Résultat |
|---|---|
| Windows natif | la boîte de l'Explorateur s'ouvre et fonctionne bien, selon le porteur du projet |
| WSLg, tel quel | aucune boîte ne s'ouvre : le bus de session n'a pas de portail et `zenity` n'est pas installé, donc `rfd` rend « annulé » sans rien montrer |
| WSLg, avec `zenity` 4.2.1 | la boîte de `zenity` (GTK 4) s'ouvre et fonctionne bien, selon le porteur du projet. `apt install zenity` a ajouté 36 paquets (GTK 4, libadwaita, GStreamer), sans changer Mesa (`mesa-vulkan-drivers` inchangé, captures d'images non touchées) |
| Bac à sable Windows | non essayé, à la demande du porteur du projet : la boîte est celle de l'Explorateur, fournie par le système |

Le porteur du projet n'a pas donné le détail de chaque observation : filtre, dossier et nom de départ, chemin accentué, annulation, fenêtre redessinée pendant la boîte, clic reçu, fermeture de la fenêtre pendant la boîte. Ces points se vérifieront par l'essai manuel du changement `sources`.

## Choix

- **`rfd` 0.18**, en dépendance normale de `ortelia-ui-egui` seulement, avec ses features par défaut (portail XDG et Wayland) : aucun paquet de développement, ni en local ni dans la CI. Le moteur GTK (`gtk3`, `gtk4`) est écarté : il demanderait les en-têtes de GTK à la compilation, pour un résultat que le portail donne déjà sur un bureau ordinaire.
- **Appel asynchrone.** L'appel synchrone s'exécute dans `eframe::App::ui`, sur le fil de la boucle d'événements : tant que la boîte est ouverte, aucune image n'est dessinée, par construction. L'appel asynchrone garde la boucle libre : le futur d'`AsyncFileDialog` est créé dans `ui` (où `set_parent` lit la fenêtre, par l'`eframe::Frame` qui donne `HasWindowHandle` et `HasDisplayHandle`), attendu sur un fil, et son résultat revient par un canal lu à chaque image.
- **Boîte attachée à la fenêtre** (`set_parent`) : sous Windows, la boîte de l'Explorateur appartient à la fenêtre d'Ortelia ; sous Linux, le portail la rattache par l'identifiant Wayland de la fenêtre. `zenity` l'ignore.
- **Poste de développement** : `zenity` installé dans WSL2 (`sudo apt install zenity`), puisque WSLg n'a pas de portail. Un bureau Linux ordinaire (GNOME, KDE) fournit le portail : rien à installer pour l'utilisateur.
- **Le repli sur une boîte dessinée en egui n'est pas nécessaire.**

## Recommandations pour `sources`

- La présentation émet une demande de fichier (ouvrir ou enregistrer, filtres, dossier et nom de départ) et la garde en attente comme une boîte : ni action, ni raccourci, ni autre boîte tant qu'elle attend.
- L'interface ouvre la boîte asynchrone attachée à la fenêtre, et rend le chemin choisi ou l'annulation par une intention ; les tests de la présentation et de l'interface envoient cette intention sans boîte.
- Sous Linux, une boîte absente (ni portail ni `zenity`) se confond avec une annulation. Les messages de `rfd` passent par la crate `log`, dont Ortelia relaie déjà les avertissements et les erreurs dans son journal (§ Journalisation de `CLAUDE.md`) : « Using zenity fallback » et l'échec de `zenity` y paraîtront. Le cas est à documenter ; un message à l'utilisateur reste possible plus tard.
- Le changement `sources` vérifie à la main, sous Windows et dans WSLg, les points que l'essai n'a pas détaillés.
