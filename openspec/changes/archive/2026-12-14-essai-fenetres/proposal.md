# Proposition : essai des fenêtres multiples

## Why

L'incrément 17 (`docs/feuille-de-route-annuaire-design.md`, « Mode design et fenêtre de design ») ouvre, en mode design, une fenêtre de design à côté de la fenêtre de l'application, dans le même processus. egui sait ouvrir une seconde fenêtre native (un *viewport* : `Context::show_viewport_immediate` ou `show_viewport_deferred`), mais rien ne dit encore qu'elle convient à Ortelia :
- qu'elle s'ouvre, se ferme et se rouvre sans erreur dans WSLg et sous Windows, où winit a déjà une instabilité connue sous WSLg ;
- laquelle des deux formes d'egui se prête à un état qui vit dans `AppState`, sans `Arc<Mutex>` ;
- que la fermeture de la fenêtre principale et la boîte « Modifications non enregistrées » se comportent bien avec une seconde fenêtre ouverte ;
- qu'elle se teste comme le reste de l'interface : egui_kittest (accessibilité, clics) et captures d'images avec lavapipe. Les sources d'egui 0.37 montrent que, quand `Context::embed_viewports` est vrai (sa valeur par défaut, qu'eframe met à faux là où il sait ouvrir des fenêtres), la seconde fenêtre est dessinée comme une `egui::Window` dans la première : c'est probablement ce que voient les tests.

C'est le premier travail de l'incrément 17. La forme de la fenêtre de design en dépend : le porteur du projet a choisi de trancher sur les résultats de l'essai, sans hypothèse de repli posée d'avance (une seconde fenêtre native, ou un panneau de la fenêtre principale).

## What Changes

- **Un programme d'essai jetable** : un exemple de `ortelia-ui-egui` (`examples/windows.rs`), fenêtre eframe minimale dont un bouton ouvre une seconde fenêtre, dessinée par `show_viewport_immediate` ou par `show_viewport_deferred` au choix ; chaque fenêtre a un compteur d'images, un champ de saisie et un bouton ; un état partagé (un compteur) montre que les deux fenêtres voient les mêmes données ; Ctrl+S est lu dans chacune. Il est retiré à la fin, comme le code d'essai des essais précédents.
- **Un test d'essai** egui_kittest, avec une capture : la seconde fenêtre est-elle visible dans l'arbre d'accessibilité et dans l'image, intégrée ou absente ? Retiré aussi, sauf s'il sert de modèle aux tests de l'incrément.
- **Les neuf critères**, dans cet ordre :
  1. ouverture et dessin de la seconde fenêtre native, sous Windows et dans WSLg ;
  2. choix entre `show_viewport_immediate` et `show_viewport_deferred`, pour un état qui vit dans `AppState` ;
  3. fermeture de la seconde fenêtre sans fermer l'application, puis réouverture ;
  4. fermeture de la fenêtre principale pendant que la seconde est ouverte, et la boîte « Modifications non enregistrées » ;
  5. taille et position de la seconde fenêtre, lisibles pour l'état de session (la position ne se lit pas sous Wayland) ;
  6. tests egui_kittest de la seconde fenêtre : nœuds d'accessibilité, clics ;
  7. capture d'images avec lavapipe ;
  8. raccourcis et focus : Ctrl+S dans la seconde fenêtre, focus clavier d'une fenêtre à l'autre ;
  9. aucune régression du test de fumée, ni de l'instabilité connue de WSLg.
- **Le compte rendu** `docs/essais/fenetres.md` : conditions, résultats par critère et par environnement, choix (forme d'egui, place de l'état, tests), et recommandation pour la fenêtre de design : seconde fenêtre native, ou panneau de la fenêtre principale si elle ne convient pas.
- **Les documents** : `CLAUDE.md` (état et table des documents), `docs/feuille-de-route-annuaire-design.md` (avancement de l'incrément 17).

Aucun comportement d'Ortelia ne change : aucune spécification touchée (`skip_specs`), aucune dépendance nouvelle, aucun format modifié.

## Capabilities

### New Capabilities

Aucune : l'essai ne livre aucun comportement. La fenêtre de design entrera dans les spécifications avec les changements suivants de l'incrément 17.

### Modified Capabilities

Aucune.

## Impact

- `ortelia-ui-egui` : un exemple et un test d'essai, retirés à la fin ; aucune dépendance nouvelle (egui et eframe 0.37 suffisent).
- `docs/essais/fenetres.md` (nouveau), `CLAUDE.md`, `docs/feuille-de-route-annuaire-design.md`.
- Le porteur du projet fait les essais à la main sous Windows et dans WSLg, d'après une liste d'observations.

**Hors périmètre** :
- le mode design lui-même : éditeur inclus dans l'exécutable, bascule design / run, deux documents dans un processus, aperçu reconstruit (changements suivants de l'incrément 17) ;
- la taille de la seconde fenêtre gardée dans `app.session.json` : l'essai dit seulement si elle se lit ;
- le bac à sable Windows, sauf si Windows natif montre un écart à expliquer ;
- macOS, qu'Ortelia ne vise pas.
