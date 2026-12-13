# Tâches : vue des problèmes

## 1. Modèle intégré et document à révision de départ (`ortelia-model`)

- [x] 1.1 Écrire `crates/ortelia-model/builtin/problems.model.json` (format courant, package `ortelia`, racine `Problems`, liste `problems`, classe `Problem` aux attributs `severity`, `message`, `object`, `feature`, `location`, énuméré `Severity` à `ERROR`, `WARNING`, `INFO`) et l'exposer dans `metamodel::builtin` sous le nom réservé `ortelia:problems`, compilé une fois (`LazyLock`) ; test : le modèle se compile, avec ses classes, ses attributs et ses littéraux dans l'ordre (scénario « Modèle intégré compilé »)
- [x] 1.2 Ajouter un constructeur de `Document` à révision de départ donnée, sans effet sur l'ouverture d'une application ; test : la première transaction d'un tel document donne la révision de départ plus un

## 2. Configuration (`ortelia-config`)

- [x] 2.1 Passer `app.json` au format `0.23` : constante, `examples/annuaire/app.json`, `examples/model-editor/app.json`, fichiers et textes des tests ; test : le scénario « Ancienne version » (`0.22` refusée)
- [x] 2.2 Clé `document` du widget `Table` (`TableDocument { App, Problems }` dans `CheckedTableView`), chemin `data` vérifié contre le modèle intégré, clé refusée sur les autres widgets et la vue ; nouvelles erreurs avec leurs messages dans `config.ftl` (fr, en) et leurs exemples ; tests des scénarios de « Document d'une table »
- [x] 2.3 Restrictions d'une table du document des problèmes (`receive`, `toolbar`, `contextMenu`, `presentations` refusés, `send` accepté) ; tests des scénarios de « Restrictions d'une table du document des problèmes »
- [x] 2.4 Clé `followSelection` du widget `Tree` (`CheckedTree`), erreur pour un arbre sans `receive`, clé refusée ailleurs ; message et exemple ; tests des scénarios de « Suivi de la sélection d'un arbre »
- [x] 2.5 Régénérer les schémas (`cargo xtask gen-schemas`) et compléter les attentes de `xtask/src/schemas.rs` ; test : `cargo xtask gen-schemas --check` passe, et le scénario « Clés dans le schéma »

## 3. Document des problèmes (`ortelia-presentation`, module `problems`)

- [x] 3.1 Construire le document : un `Problem` par problème de la révision, avec le message (cache par message), le libellé de l'objet et de son conteneur (`ObjectLabels`, jeu par défaut), les libellés des propriétés ; fragment greffé dans un document neuf qui reprend la révision du précédent plus un ; cibles et clés gardées à côté ; tests des scénarios de « Contenu du document des problèmes »
- [x] 3.2 Reconstruire à chaque nouvelle révision validée et à chaque changement de langue, et seulement si une vue désigne le document (`Option` dans `OpenedApp`) ; compteur de constructions pour les tests ; tests des scénarios de « Reconstruction du document des problèmes »
- [x] 3.3 Lecture seule : ni source, ni écriture, ni validation, ni drapeau de modification, aucune action ; tests du scénario « Problèmes sans modification » (titre sans astérisque, barre d'état inchangée)

## 4. Table des problèmes (`ortelia-presentation`)

- [x] 4.1 Construire la `TableView` d'une vue du document des problèmes avec le modèle intégré (colonnes déduites) et lire ses lignes dans ce document ; source de libellés tirée de `ui.ftl` (en-têtes, littéraux `✖ Erreur`… ; nouveaux messages dans `Message`, `Message::samples` et les deux catalogues), reprise au changement de langue ; tests des scénarios « Ligne d'un nom invalide », « En-têtes en français », « En-têtes en anglais », « Erreur en anglais » et « Filtre sur la sévérité »
- [x] 4.2 Tri par sévérité selon la gravité, ordre du document à égalité ; test du scénario « Erreurs d'abord »
- [x] 4.3 Remappage de la sélection, de la ligne d'ancrage et de la ligne courante par clé après une reconstruction (`TableView::remap`), sans événement, et événement de la préparation jeté pour une table des problèmes ; tests des scénarios « Un problème corrigé sur deux », « Sélection gardée au changement de langue », « Problème sélectionné corrigé » et « Problème retiré sans envoi »
- [x] 4.4 Traduire l'événement d'une table des problèmes en objets fautifs (ordre de la liste, sans doublon) avant le broker ; tests des scénarios « Clic sur un problème » et « Deux problèmes d'un même objet »

## 5. Suivi de la sélection dans l'arbre (`ortelia-presentation`)

- [x] 5.1 État du suivi dans `TreeView` (initial depuis `followSelection`), intention de bascule sans effet sur la sélection ni événement, `TreeRef::follow()` ; tests des scénarios de « Bouton de suivi de la sélection »
- [x] 5.2 Réception suivie : ancêtre montré le plus proche, doublons retirés, ancêtres dépliés, ligne d'ancrage et ligne courante, `cursor_moves` incrémenté, aucun envoi ; réception inchangée sans suivi actif ; tests des scénarios de « Réception d'une sélection suivie » et de « Réception d'une sélection par l'arbre » (dont « Suivi inactif »)
- [x] 5.3 État de session des arbres (`trees` de `SessionFile`) : écrit pour les arbres qui déclarent la clé, restauré, ignoré pour une vue qui ne la déclare plus ; tests des scénarios de « Suivi de la sélection enregistré »

## 6. Formulaire (`ortelia-presentation`)

- [x] 6.1 À la réception, remplacer un objet montré en ligne d'un champ de contenu par l'ancêtre qui le montre (parcours de `form::content`), en répétant depuis l'ancêtre ; tests des scénarios « Condition montrée par sa contrainte » et « Objet qui n'est pas montré en ligne », et les scénarios existants de « Objet montré » toujours verts

## 7. Interface (`ortelia-ui-egui`)

- [x] 7.1 Dessiner le SVG `icons/follow.svg` pour Ortelia et l'enregistrer avec les icônes intégrées ; dessiner le bouton de suivi au-dessus des lignes de l'arbre (`Button::selectable`, nom d'accessibilité et infobulle), qui émet la bascule ; vérifier l'API d'egui 0.37 dans Context7 ou les sources ; tests egui_kittest des scénarios « Bouton de l'éditeur » et « Bouton en anglais », et absence du bouton dans l'annuaire
- [x] 7.2 Défilement de l'arbre jusqu'à la ligne révélée ; test egui_kittest du scénario « Personne révélée hors de la zone visible »
- [x] 7.3 Table des problèmes dessinée par la table existante ; test egui_kittest : en-têtes et cellules affichés, un clic sur une ligne émet la sélection de cette ligne

## 8. Éditeur de modèles (`examples/model-editor`)

- [x] 8.1 Disposition : split `ecran` vertical (75, 25), vue `problemes` en bas, arbre qui reçoit `selection` avec `"followSelection": true` ; tests des scénarios de « Disposition de l'éditeur » et l'ouverture sans erreur, avertissement ni problème en `fr` et en `en`
- [x] 8.2 Tests de bout en bout de « Aller à un problème dans l'éditeur » (attribut d'une classe repliée, condition d'une contrainte, problème corrigé, suivi inactif, langue changée)
- [x] 8.3 Captures : nouvelle capture `model_editor_problems` ; références des captures de l'éditeur refaites (`UPDATE_SNAPSHOTS=1` dans WSL2), chacune regardée avant d'être gardée

## 9. Mesure (`ortelia-presentation`, exemple `table-bench`)

- [x] 9.1 Mesurer dans `table-bench` la reconstruction du document des problèmes pour 100 000 problèmes (`nom` de chaque personne vidé par une transaction), avec la préparation de sa table ; seuil de 200 ms ; le test de `table-bench` sur `examples/annuaire` passe ; mesure en release sur 100 000 personnes notée dans le bilan

## 10. Documentation

- [x] 10.1 `docs/architecture-couches.md` : décisions D159 et suivantes (document dérivé, modèle intégré, lien hors du Store, désignation `document`, colonnes d'Ortelia, document neuf et révision continuée, sélection remappée et reconstruction silencieuse, envoi des objets fautifs, suivi de l'arbre, objet montré en ligne) ; vérification : relecture
- [x] 10.2 `CLAUDE.md` (état, `app.json` 0.23, conventions egui du bouton de suivi), `docs/feuille-de-route-annuaire-design.md` (`vue-problemes` terminé, incrément 15 terminé), `docs/feuille-de-route.md` (piste « Vue des problèmes » réalisée) ; vérification : relecture

## 11. Vérification d'ensemble

- [x] 11.1 `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh`) au vert
- [x] 11.2 Essai manuel dans l'éditeur, sur une copie de `examples` (`tools/launch.sh -- ~/examples-copie/model-editor`), par le porteur du projet

## Workflow follow-up

- Archiver le changement après l'essai manuel (`/openspec-archive-change vue-problemes`).
