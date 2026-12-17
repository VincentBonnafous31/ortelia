# Essai : fenêtres multiples

Résultats de l'essai du changement OpenSpec `essai-fenetres`, premier travail de l'incrément 17 (`docs/feuille-de-route-annuaire-design.md`, « Mode design et fenêtre de design »). Il s'agissait de vérifier, avant de construire le mode design, qu'une seconde fenêtre native ouverte par egui convient à la fenêtre de design : sous Windows et dans WSLg, avec l'état d'Ortelia, la fermeture, l'état de session, le clavier, les tests et les captures.

## Conditions

| | |
|---|---|
| Date | 2026-12-14 |
| Code | branche `mode-design`, exemple jetable `crates/ortelia-ui-egui/examples/windows.rs` et son test d'essai (retirés après l'essai) |
| Bibliothèques | egui et eframe 0.37.0 (winit 0.30.13), egui_kittest 0.37.0 ; aucune dépendance nouvelle |
| Environnements | Windows 11 (compilation native) ; WSL2, Ubuntu 26.04, WSLg (Wayland) ; le bac à sable Windows n'a pas été essayé (aucun écart à expliquer sous Windows) |
| Programme d'essai | une fenêtre eframe dont une case ouvre une seconde fenêtre, dessinée au choix par `Context::show_viewport_immediate` ou `show_viewport_deferred` ; un compteur partagé et un bouton « +1 » dans chaque fenêtre, un compteur d'images et un champ de saisie par fenêtre, Ctrl+S lu dans chacune, un journal ; dans la seconde, sa taille (`ViewportInfo::inner_rect`) et sa position (`outer_rect`) lues, gardées à sa fermeture et rendues à sa réouverture (`ViewportBuilder::with_inner_size`, `with_position`) ; une case « modifications non enregistrées » qui fait intercepter la fermeture de la fenêtre principale (`ViewportCommand::CancelClose` et une boîte, comme `OrteliaApp::intercept_close`) ; une case qui force `Context::set_embed_viewports` |

## Les deux formes d'egui

D'après les sources d'egui 0.37 (`egui/src/context.rs`) :

| | `show_viewport_immediate` | `show_viewport_deferred` |
|---|---|---|
| Fermeture | `FnMut`, appelée tout de suite, sur le fil principal | `Fn + Send + Sync + 'static`, gardée par egui, appelée quand la fenêtre se redessine |
| État | emprunté à l'application (`&mut`), comme l'`AppState` d'Ortelia | partagé derrière un `Arc<Mutex<_>>` ou un `Arc<RwLock<_>>` |
| Redessin | la fenêtre parente et l'enfant se redessinent ensemble | chaque fenêtre seule |
| Sans fenêtre native (`embed_viewports` vrai, ou moteur sans rendu des viewports) | dessinée comme une `egui::Window` dans la parente | dessinée comme une `egui::Window` dans la parente si `embed_viewports` est vrai ; sinon jamais appelée |

Les deux s'appellent à chaque image tant que la fenêtre doit exister ; la demande de fermeture se lit dans `ViewportInfo::close_requested` de la fenêtre enfant, et la parente cesse alors de l'appeler.

## Résultats

| # | Critère | Windows | WSLg |
|---|---|---|---|
| 1 | La seconde fenêtre s'ouvre en vraie fenêtre, avec son titre et ses décorations, et se dessine | oui, deux formes | oui, deux formes |
| 2 | Le compteur partagé se met à jour dans les deux fenêtres | oui | oui |
| 3 | Sa croix la ferme sans fermer l'application ; la case la rouvre | oui | oui |
| 4 | Fermeture de la principale, la seconde ouverte : boîte de confirmation, « Annuler » garde les deux fenêtres ; sans modification, les deux se ferment | oui | oui |
| 5 | Taille et position lues, gardées à la fermeture, rendues à la réouverture | la fenêtre revient à sa taille et à sa place | jugé satisfaisant par le porteur du projet ; sous Wayland, une application ne lit ni ne choisit en principe la position de sa fenêtre (comme la fenêtre principale d'Ortelia) |
| 6 | Ctrl+S lu dans la fenêtre qui a le focus ; la frappe d'un champ ne va pas dans l'autre fenêtre | oui | oui |
| 7 | Ouvertures et fermetures répétées, lancements répétés | sans erreur | sans erreur propre aux fenêtres multiples (voir ci-dessous) |

**Stabilité sous WSLg.** Un premier lancement de l'essai dans WSLg a échoué au démarrage (« Connection reset by peer », puis `WinitEventLoop(ExitFailure(1))`). Huit lancements rapprochés de quelques secondes ont échoué six fois pour l'essai, et quatre fois pour Ortelia lui-même sur l'annuaire, avec la même erreur, avant toute seconde fenêtre : c'est l'instabilité déjà connue de winit sous Wayland dans WSLg, qui touche aussi `main`. Les lancements rapprochés ont fini par faire redémarrer le serveur d'affichage de WSLg (prise X recréée ; `XOpenDisplayFailed` par X11, qui avait réussi trois fois sur trois juste avant). Après `wsl --shutdown`, le porteur du projet a fait tous les essais dans WSLg sans erreur. Windows fait foi.

## Tests et captures

Un test d'essai a dessiné le programme par `Harness::builder().build_eframe(..)`, la seconde fenêtre ouverte :

| Forme | `embed_viewports` forcé | Ce que voit egui_kittest |
|---|---|---|
| immédiate | non | la seconde fenêtre, intégrée en `egui::Window` dans la principale (classe `EmbeddedWindow`) ; ses widgets dans l'arbre d'accessibilité, sous le nom de la fenêtre ; un clic sur son « +1 » reçu |
| différée | non | rien : la fermeture est gardée et jamais appelée, faute de fenêtre native |
| immédiate ou différée | oui | intégrée, comme ci-dessus ; clic reçu |

egui_kittest ne lit et n'injecte que le viewport racine et n'installe pas de rendu des viewports immédiats : la forme immédiate s'y replie d'elle-même sur une fenêtre intégrée. La capture (lavapipe) montre la seconde fenêtre intégrée par-dessus la principale, avec sa barre de titre ; sa taille et sa position lues valent `None`. egui_kittest vérifie qu'un champ de saisie a un nom d'accessibilité dans la seconde fenêtre comme dans la principale.

## Choix

- **Une seconde fenêtre native pour la fenêtre de design** : tous les critères passent sous Windows et dans WSLg ; le repli sur un panneau de la fenêtre principale n'est pas nécessaire.
- **La forme immédiate** (`show_viewport_immediate`) : sa fermeture emprunte l'état de l'application, comme le dessin de la fenêtre principale emprunte l'`AppState` ; pas d'`Arc<Mutex<AppState>>`, contraire au mode immédiat d'Ortelia. Son coût (les deux fenêtres redessinées ensemble) ne compte pas pour Ortelia, qui ne redessine qu'à l'événement. Et elle se teste telle quelle par egui_kittest, intégrée à la fenêtre principale.
- **L'état de session** peut garder la taille de la fenêtre de design et, là où le système la donne, sa position : lues dans `ViewportInfo` pendant qu'elle est ouverte, rendues par son `ViewportBuilder`.

## Recommandations pour l'incrément 17

- Dessiner la fenêtre de design par `ctx.show_viewport_immediate(ViewportId::from_hash_of(..), builder, |ui, class| ..)` depuis `OrteliaApp::ui`, après la fenêtre principale, tant que le mode design est actif ; son contenu par une fonction de `ortelia-ui-egui` qui reçoit un `&mut Ui` et l'état de la présentation, comme `draw_main_window`.
- Lire la demande de fermeture de la fenêtre de design dans son propre `ViewportInfo::close_requested`, et la traduire en intention (sortie du mode design, ou fenêtre masquée) : la fermeture de la fenêtre principale garde son interception actuelle.
- Lire les raccourcis de chaque fenêtre dans son propre `ctx.input` : chaque fenêtre ne reçoit que les touches de son focus.
- Tests : la fenêtre de design paraît intégrée dans le `Harness` ; ses widgets se cherchent sous son nom de fenêtre, ses intentions s'y cliquent comme celles de la fenêtre principale ; une capture la montre en `egui::Window`. Tester aussi son contenu seul, par un `Harness` qui le dessine directement, pour des captures qui ne dépendent pas de sa place dans la principale.
- État de session : sa taille et, sous Windows, sa position, gardées à sa fermeture et à celle de l'application.
