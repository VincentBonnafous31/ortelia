# Tâches : essai d'intégration du globe

Le code se fait dans `C:\Projets\ortelia-essai-globe`, branche `essai-globe-code`, qui n'est pas fusionnée. Le compte rendu et les documents se font dans le dépôt habituel, branche `essai-globe` (design.md, § 1). Les commandes `cargo` de l'essai se lancent dans WSL2 avec `CARGO_TARGET_DIR=~/target/ortelia-essai-globe`, sauf la compilation Windows (PowerShell, `target\` du dossier de l'essai).

## 1. Préparation

- [x] 1.1 Convenir de la révision de Mercatia avec le porteur du projet, qui l'enregistre par un commit ; la cloner dans `C:\Projets\mercatia-essai` (design.md, § 2). Vérifier : `git -C ../mercatia-essai rev-parse HEAD` donne cette révision, `git status` y est vide, et le dépôt de travail de Mercatia n'a pas changé.
- [x] 1.2 Créer les branches `essai-globe` et `essai-globe-code`, et le dossier de travail de la seconde (design.md, § 1) ; produire le fond de carte avec la commande `explore` du clone. Vérifier : `git worktree list` montre les deux dossiers, et `explore` affiche un globe sur ce poste.
- [x] 1.3 Mesurer la référence sur `main` : taille des exécutables Windows et Linux en `--release`, mémoire privée avec `examples/reseau-meteo` ouvert (design.md, § 8). Vérifier : les valeurs et la révision d'Ortelia sont dans `compte-rendu.md`.

## 2. Vue d'essai

- [x] 2.1 Ajouter `mercatia-core` à `ortelia-presentation` et `mercatia-egui` à `ortelia-ui-egui`, et passer `serde` à la version que Mercatia exige. Vérifier : `cargo build` réussit sous Linux et Windows ; `cargo xtask check-layers` ne signale rien ; `cargo tree -p ortelia-presentation` ne contient ni `wgpu` ni `egui` ; `cargo tree -d` comparé à `main` est consigné (critères 1 et 2).
- [x] 2.2 Ajouter le widget `Globe` (`send`, `receive`) à `ortelia-config`, avec son schéma et son métamodèle, et le déclarer dans `examples/reseau-meteo/app.json` (design.md, § 5). Vérifier : `cargo xtask gen-schemas` ne laisse aucun écart, et `cargo test -p ortelia-config -p ortelia-model` passe.
- [x] 2.3 Écrire `ortelia-presentation/src/globe.rs` : scène construite depuis le document, sélection reçue et émise, demande de déplacement (design.md, §§ 3, 5 et 6). Vérifier : les tests de la présentation du § 11 passent.
- [x] 2.4 Écrire `ortelia-ui-egui/src/globe.rs` : widget, clic traduit en intention, sélection reposée, `focus`, bandeau de mesure (design.md, §§ 3, 4 et 8). Vérifier : dans l'application lancée sous Windows, un clic sur une station la sélectionne dans l'arbre, et inversement.
- [x] 2.5 Traiter les erreurs (design.md, § 7) : gestionnaire d'erreur de wgpu, rendu indisponible, fond absent ou illisible. Vérifier : chaque cas provoqué montre un message et laisse Ortelia ouvert ; un test d'interface couvre le rendu indisponible.

## 3. Mesures

- [x] 3.1 Mesurer la taille des exécutables avec le globe, sous Windows et Linux, et l'écart avec la référence (critère 3). Vérifier : les valeurs sont dans `compte-rendu.md`.
- [x] 3.2 Mesurer la fluidité, le repos, la mémoire et la reconstruction de la scène sous Windows (design.md, § 8 ; critères 5 et 6). Vérifier : chaque ligne du tableau du § 8 a une valeur dans `compte-rendu.md`.
- [x] 3.3 Essayer la capture avec lavapipe, deux fois de suite, et passer `tools/check.sh` (critère 8). Vérifier : le résultat des deux est dans `compte-rendu.md`, échecs compris.
- [x] 3.4 Si le porteur du projet le demande, pousser `essai-globe-code` avec une dépendance `git` et ouvrir une pull request en brouillon. Vérifier : le résultat de la CI sous Linux et Windows est dans `compte-rendu.md`, ou la mention qu'elle n'a pas été essayée.

## 4. Essais à la main

- [x] 4.1 Windows : la liste d'observations (design.md, § 9), par le porteur du projet. Vérifier : les neuf réponses sont dans `compte-rendu.md`.
- [x] 4.2 WSLg : lancement par le porteur du projet et mesure par script. La liste n'y est pas refaite point par point, en accord avec lui : le code est le même que sous Windows. Vérifier : `compte-rendu.md` le dit, avec les mesures sous WSLg.

## 5. Conclusion

- [x] 5.1 Terminer `compte-rendu.md` : réponse à chaque critère, liste ordonnée des demandes pour Mercatia (design.md, § 10, confirmée ou corrigée), et conclusion convenue avec le porteur du projet. Vérifier : chacun des neuf critères y a une réponse appuyée sur une mesure ou une observation.
- [x] 5.2 Mettre à jour `docs/historique.md` (un paragraphe parmi les essais, et la phrase qui dit que l'essai du globe n'a pas eu lieu) et `docs/feuille-de-route.md` (étape « Globe 3D », « Carte et globe »). Vérifier : aucun des deux ne contredit le compte rendu.
- [x] 5.3 Relire le diff de `essai-globe`, puis `/verifier`. Vérifier : `tools/check.sh` est au vert, et `git diff main -- crates examples Cargo.toml Cargo.lock schemas` est vide.

## Workflow follow-up

- Commit et pull request de `essai-globe`, à la demande du porteur du projet.
- Archivage du changement (`/openspec-archive-change`), sans spécification à fusionner ; `compte-rendu.md` est archivé avec lui.
- La branche `essai-globe-code`, son dossier de travail et le clone `C:\Projets\mercatia-essai` sont gardés jusqu'à la vraie vue `Globe`, puis supprimés avec l'accord du porteur du projet.
