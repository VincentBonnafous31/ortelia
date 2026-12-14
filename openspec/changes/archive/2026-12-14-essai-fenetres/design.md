# Conception : essai des fenêtres multiples

## Context

- **Ortelia** est une application eframe 0.37 (winit 0.30.13). `OrteliaApp` (`ortelia-ui-egui`) possède l'`AppState` de la présentation ; `eframe::App::ui(&mut self, ui, frame)` la dessine à chaque image, sur le fil principal, et lui passe les intentions de l'image.
- **Les viewports d'egui 0.37** (`egui/src/context.rs`, lu dans les sources) :
  - `show_viewport_immediate(id, builder, FnMut(&mut Ui, ViewportClass) -> T)` : la fermeture est appelée tout de suite, sur le fil principal, sans `Send` ; elle peut donc emprunter `&mut self.state`. En contrepartie, la fenêtre parente et la fenêtre enfant se redessinent ensemble : chaque image de l'une redessine l'autre ;
  - `show_viewport_deferred(id, builder, Fn(&mut Ui, ViewportClass) + Send + Sync + 'static)` : la fermeture est gardée et appelée quand la fenêtre enfant doit se redessiner, seule ; l'état partagé doit être derrière un `Arc<Mutex<_>>` ou un `Arc<RwLock<_>>` ;
  - les deux s'appellent à chaque image tant que la fenêtre doit exister ; la demande de fermeture se lit dans `ViewportInfo::close_requested` de la fenêtre enfant ;
  - `Context::embed_viewports` : vrai par défaut, eframe le met à faux là où il sait ouvrir des fenêtres natives. Vrai, ou sans moteur de rendu de viewports, la fenêtre enfant est dessinée comme une `egui::Window` dans la parente (`ViewportClass::EmbeddedWindow`).
- **egui_kittest 0.37** : `Harness` ne lit et n'injecte que le viewport racine (`ViewportId::ROOT`), d'après ses sources. On s'attend donc à ce qu'une fenêtre enfant y soit intégrée à la fenêtre racine, ou absente ; c'est à vérifier.
- **Le poste** : WSL2 (Ubuntu 26.04, WSLg, Wayland), où winit a une erreur intermittente connue (« Error dispatching event loop ») ; Ortelia se compile aussi nativement sous Windows.

## Goals / Non-Goals

**Goals :**
- Savoir si une seconde fenêtre native convient à la fenêtre de design, sous Windows et dans WSLg.
- Choisir la forme d'egui et la place de l'état.
- Savoir comment la tester, et la capturer.
- Recommander la forme de la fenêtre de design aux changements suivants de l'incrément 17, ou le repli sur un panneau de la fenêtre principale.

**Non-Goals :**
- Construire le mode design, ou écrire ses spécifications.
- Garder le programme d'essai.

## Decisions

### 1. Un exemple de `ortelia-ui-egui`

Le programme d'essai est un exemple, `crates/ortelia-ui-egui/examples/windows.rs`, lancé par `cargo run -p ortelia-ui-egui --example windows`. Un exemple plutôt que le binaire `ortelia` : l'essai ne touche aucune spécification, et rien n'est à retirer de l'application ensuite. Aucune dépendance nouvelle : eframe et egui suffisent.

Son état, possédé par l'application comme l'`AppState` d'Ortelia : un compteur partagé, le texte d'un champ par fenêtre, l'ouverture de la seconde fenêtre, la forme choisie (immédiate ou différée), un journal des événements (dernier Ctrl+S reçu, et par quelle fenêtre ; demandes de fermeture).

La fenêtre principale montre :
- une case « seconde fenêtre ouverte » et un choix « immédiate / différée » ;
- le compteur partagé, avec un bouton « +1 » ;
- un compteur d'images de la fenêtre ;
- un champ de saisie ;
- le journal ;
- une case « modifications non enregistrées » : cochée, la fermeture de la fenêtre principale est interceptée (`CancelClose`, comme `OrteliaApp::intercept_close`) et une boîte modale demande de confirmer.

La seconde fenêtre montre son propre compteur d'images, le compteur partagé et son bouton « +1 », un champ de saisie, et sa taille (`ViewportInfo::inner_rect`) et sa position (`outer_rect`) telles qu'egui les lit.

### 2. Les deux formes d'egui

- **Immédiate** : la fermeture emprunte l'état de l'application, comme le ferait l'`AppState` d'Ortelia.
- **Différée** : l'état est mis dans un `Arc<Mutex<_>>` pour la durée de l'essai, ce qu'Ortelia devrait faire de son `AppState` entier.

L'essai compare le coût de chacune (compteurs d'images : la fenêtre au repos se redessine-t-elle quand l'autre est active ?) et ce qu'elle impose au code d'Ortelia. Hypothèse à confirmer : la forme immédiate convient, car Ortelia ne redessine qu'à l'événement et la fenêtre de design partage tout l'état de l'application.

### 3. Liste d'observations, sous Windows et dans WSLg

Pour chaque forme d'egui :
1. la seconde fenêtre s'ouvre, a son titre et ses décorations, se dessine ; ce que montre le journal de winit et d'eframe ;
2. « +1 » dans une fenêtre met à jour l'autre ;
3. la croix de la seconde fenêtre la ferme sans fermer l'application ; la case la rouvre, à sa dernière taille ou non ;
4. la fermeture de la fenêtre principale, la seconde ouverte : avec la case « modifications » cochée, la boîte s'affiche et l'annulation garde les deux fenêtres ; sans elle, les deux se ferment ;
5. la taille et la position lues de la seconde fenêtre, après l'avoir déplacée et redimensionnée ;
6. Ctrl+S, le focus dans chaque fenêtre ; la frappe dans le champ d'une fenêtre ne va pas dans l'autre ;
7. dix ouvertures et fermetures de suite, puis cinq lancements de suite : l'erreur de winit sous WSLg apparaît-elle plus souvent qu'avec une seule fenêtre ?

### 4. Test et capture

Un test d'essai, dans `ortelia-ui-egui`, dessine la même fenêtre par `Harness::new_eframe` avec la seconde fenêtre ouverte :
- la seconde fenêtre est-elle dans l'arbre d'accessibilité (ses boutons trouvés par `get_by_label`), intégrée en `egui::Window`, ou absente ?
- un clic sur son « +1 » est-il reçu ?
- forcer `ctx.set_embed_viewports(true)` change-t-il le résultat ?
- une capture (lavapipe) montre-t-elle la seconde fenêtre, et où ?

Si la seconde fenêtre n'est visible des tests qu'intégrée, le compte rendu recommande comment tester la fenêtre de design : son contenu dessiné par une fonction appelable dans un `Harness` à part, comme on teste aujourd'hui chaque vue.

### 5. Le compte rendu et le choix

`docs/essais/fenetres.md` : conditions (versions, environnements), résultats par critère et par environnement, choix de la forme d'egui et de la place de l'état, façon de tester ; puis la recommandation, à décider avec le porteur du projet :
- **seconde fenêtre native**, si les critères 1 à 4 passent sous Windows et WSLg et que les tests ont une forme satisfaisante ;
- **panneau de la fenêtre principale** (un split egui_tiles « Design | Application »), sinon ; la logique (deux documents, aperçu) ne change pas, seul le dessin change.

La recommandation retenue s'écrit dans `docs/feuille-de-route-annuaire-design.md`, à l'incrément 17.

### 6. Retrait

L'exemple et le test d'essai sont retirés à la fin ; `git diff main -- Cargo.toml Cargo.lock crates/ortelia-ui-egui` ne montre que ce que le compte rendu recommande de garder (rien, a priori).

## Risks / Trade-offs

- **L'instabilité de winit sous WSLg** peut masquer un défaut propre aux fenêtres multiples. Mitigation : comparer avec le même nombre de lancements à une seule fenêtre, et refaire sous Windows, qui fait foi.
- **egui_kittest ne voit peut-être pas la seconde fenêtre native.** Ce n'est pas un échec de l'essai : la recommandation dit alors comment tester le contenu de la fenêtre de design sans elle.
- **La forme différée imposerait un `Arc<Mutex<AppState>>`**, contraire au mode immédiat d'Ortelia, où l'état vit dans l'application. Si la forme immédiate convient, elle est retenue.
