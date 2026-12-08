# Conception : essai de la boîte de choix de fichier

## Context

- Ortelia est une application eframe 0.37 (winit 0.30.13), dessinée par egui en mode immédiat : `eframe::App::ui` est appelée à chaque image, sur le fil principal, qui porte la boucle d'événements de winit.
- La boîte de choix de fichier est du code d'interface : elle ira dans `ortelia-ui-egui` (couche 4). La règle des couches interdit aux couches 0 à 3 d'atteindre une bibliothèque d'interface ; `rfd` n'en fait pas partie pour `xtask check-layers`, mais il n'a rien à faire sous la couche 4.
- `rfd` 0.18.0, d'après sa documentation (Context7, `/polymeilex/rfd`) :
  - `FileDialog` (synchrone) : `pick_file`, `save_file`, `add_filter(nom, &[extensions])`, `set_directory`, `set_file_name`, `set_title`, `set_parent(&fenêtre)` (une fenêtre qui donne `HasWindowHandle + HasDisplayHandle`, de raw-window-handle 0.6) ;
  - `AsyncFileDialog` : les mêmes méthodes, qui rendent un futur, à attendre sur un autre fil (par `pollster::block_on`, par exemple) ;
  - Linux : deux moteurs exclusifs, le portail XDG (feature par défaut `xdg-portal`, avec `wayland`), qui passe par D-Bus et retombe sur `zenity` sans portail, ou GTK (`gtk3`, `gtk4`), qui demande les en-têtes de GTK à la compilation ;
  - `set_parent` : Windows, macOS, et Linux avec le portail seulement.
- Le poste de développement : WSL2 (Ubuntu 26.04, WSLg, Wayland `wayland-0`, bus de session D-Bus présent), sans `xdg-desktop-portal` installé. Ortelia se compile aussi nativement sous Windows (`cargo build`, `target\` du dépôt), et le bac à sable Windows teste un système vierge.
- eframe donne la fenêtre à l'application par `eframe::Frame`, qui implémente `HasWindowHandle` et `HasDisplayHandle` : c'est ce que `set_parent` attend.

## Goals / Non-Goals

**Goals :**
- Savoir si la boîte native de `rfd` convient dans WSLg, sous Windows et dans le bac à sable, et ce qu'elle demande à la compilation et à l'exécution.
- Choisir l'appel synchrone ou asynchrone, et la façon d'attacher la boîte à la fenêtre.
- Recommander au changement `sources` la forme de l'intégration.

**Non-Goals :**
- Intégrer la boîte dans Ortelia, écrire ses spécifications ou ses tests : changement `sources`.
- Garder le programme d'essai : il est retiré, et `Cargo.toml` et `Cargo.lock` reviennent à leur état d'avant.

## Decisions

### 1. Un exemple de `ortelia-ui-egui`

Le programme d'essai est un exemple, `crates/ortelia-ui-egui/examples/file_dialog.rs`, lancé par `cargo run -p ortelia-ui-egui --example file_dialog`. `rfd` est ajouté au workspace et en dépendance de développement de `ortelia-ui-egui` : l'exécutable `ortelia` n'en dépend pas pendant l'essai (`cargo tree -p ortelia -i rfd` ne le trouve pas).

Un exemple plutôt qu'un test : la boîte demande un affichage et un utilisateur, et un test qui l'ouvrirait bloquerait `cargo test`. Plutôt que le binaire `ortelia` : l'essai ne touche aucune spécification, et rien n'est à retirer de l'application ensuite.

La fenêtre montre :
- quatre boutons : « Ouvrir (sync) », « Ouvrir (async) », « Enregistrer sous (sync) », « Enregistrer sous (async) », et une case « attachée à la fenêtre » qui appelle `set_parent` ;
- le filtre « Modèles » (`model.json`) puis « JSON » (`json`), le dossier de départ (le dossier courant) et le nom de départ `nouveau.model.json` pour l'enregistrement ;
- le dernier résultat : le chemin choisi (affiché tel que `Path::display` le donne), « annulé », ou l'erreur ;
- un compteur d'images, mis à jour à chaque `ui`, avec `ctx.request_repaint()` pour qu'il tourne en continu : s'il s'arrête pendant que la boîte est ouverte, la fenêtre est figée ;
- un bouton « Clic » qui note l'heure du dernier clic reçu : un clic qui passe pendant que la boîte est ouverte montre une boîte non modale.

L'appel asynchrone : le futur de `AsyncFileDialog` est créé sur le fil principal (là où `set_parent` lit la fenêtre), puis attendu sur un fil lancé par `std::thread::spawn` avec `pollster::block_on` ; le résultat revient par un canal (`std::sync::mpsc`, l'équivalent d'une `BlockingQueue` de Java), lu à chaque image. Il faut `pollster` en dépendance de développement aussi.

### 2. Trois environnements, une liste d'observations

L'essai se fait à la main, par le porteur du projet, d'après une liste fixe, la même dans chaque environnement :

| Environnement | Lancement |
|---|---|
| WSLg | `cargo run -p ortelia-ui-egui --example file_dialog` dans WSL2 |
| Windows | `cargo run -p ortelia-ui-egui --example file_dialog` dans PowerShell, à la racine du dépôt |
| Bac à sable | l'exemple compilé en release sous Windows (`target\release\examples\file_dialog.exe`), copié dans le dossier partagé du bac à sable (`tools/sandbox/app`), lancé à la main dans le bac à sable |

Observations, pour chaque bouton (sync, async ; attachée ou non) :
1. la boîte s'ouvre-t-elle, et laquelle (Explorateur, GTK, KDE, zenity) ; message d'erreur sinon ;
2. le filtre, le dossier et le nom de départ sont-ils ceux demandés ;
3. le chemin rendu, pour un fichier `é.model.json` dans un dossier `Données` ;
4. l'annulation (bouton Annuler, Échap) rend-elle « annulé » ;
5. pendant que la boîte est ouverte : le compteur tourne-t-il, le bouton « Clic » répond-il, le système dit-il « ne répond pas » après dix secondes, la boîte reste-t-elle au-dessus quand on clique sur la fenêtre principale ;
6. la fermeture de la fenêtre principale (croix) pendant que la boîte est ouverte : refusée, différée ou plantage.

Dans WSLg, l'essai est fait d'abord tel quel (pas de portail), puis, si la boîte ne s'ouvre pas, avec `zenity`, puis avec `xdg-desktop-portal` et `xdg-desktop-portal-gtk` : le compte rendu dit le premier qui suffit. WSLg n'est que l'environnement de développement : un bureau Linux ordinaire (GNOME, KDE) a un portail.

### 3. Compilation et dépendances

Avant les essais à la main, je vérifie :
- `cargo build -p ortelia-ui-egui --example file_dialog` dans WSL2 et sous Windows ;
- `cargo clippy --workspace --all-targets --target x86_64-pc-windows-msvc` (comme `tools/check.sh`) ;
- `cargo tree -d -p ortelia-ui-egui` : les crates en double qu'ajoute `rfd` (wayland, zbus…), à comparer avec celles d'eframe ;
- les paquets système demandés à la compilation : aucun avec le portail (Rust pur attendu), les en-têtes de GTK sinon ; la CI ne doit pas en recevoir un nouveau sans raison.

### 4. Ce que le compte rendu recommande à `sources`

Le compte rendu se termine par une recommandation pour `sources`, à confirmer par les mesures. Celle attendue :
- la présentation émet une demande de fichier (ouvrir ou enregistrer, filtre, nom de départ) et garde la réponse attendue, comme une boîte de confirmation ;
- l'interface ouvre la boîte native et renvoie le chemin choisi, ou l'annulation, par une intention ;
- les tests de la présentation et de l'interface répondent à la demande sans boîte.

L'appel asynchrone est attendu si l'appel synchrone fige la fenêtre au point que le système la dise « ne répond pas ». Le choix final revient aux mesures.

### 5. Repli

Si la boîte native ne s'ouvre pas dans WSLg sans installation lourde, ou si elle n'est pas fiable sous Windows, le compte rendu le dit et propose le repli : une boîte de choix dessinée en egui (liste du dossier, champ du nom, filtre), testable par egui_kittest. Le choix se fait alors avec le porteur du projet, avant `sources`.

### 6. Fin de l'essai

Le programme d'essai et les dépendances `rfd` et `pollster` sont retirés ; `Cargo.toml` et `Cargo.lock` reviennent à leur état d'avant (`git diff main -- Cargo.toml Cargo.lock crates/ortelia-ui-egui` vide). Le compte rendu donne la version et les features retenues, que `sources` ajoutera en dépendance normale.

## Risks / Trade-offs

- [L'essai dépend d'observations à la main, dans trois environnements] → la liste d'observations est fixe et le compte rendu la reprend telle quelle ; le porteur du projet donne ses résultats, que je consigne.
- [WSLg n'est pas un bureau Linux ordinaire : un échec sous WSLg ne prouve pas un échec sous GNOME ou KDE] → le compte rendu le dit ; le choix tient compte de ce qu'un poste Linux réel fournit (un portail), et de ce que le poste de développement doit installer.
- [`rfd` ajoute des crates en double (wayland, D-Bus) au graphe d'eframe] → mesuré par `cargo tree -d` ; une duplication importante, ou un paquet système nouveau dans la CI, pèse dans le choix.
- [Le bac à sable ne reçoit que l'exécutable de la CI par `tools/sandbox/test-windows.ps1`] → l'exemple, compilé localement, y est copié à la main ; le script n'est pas modifié.
