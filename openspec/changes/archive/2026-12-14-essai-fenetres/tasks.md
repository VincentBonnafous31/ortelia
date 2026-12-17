# Tâches : essai des fenêtres multiples

Les commandes `cargo` se lancent dans WSL2 avec `CARGO_TARGET_DIR=~/target/ortelia`, sauf la compilation Windows (PowerShell, `target\` du dépôt).

## 1. Programme et test d'essai

- [x] 1.1 Écrire l'exemple `crates/ortelia-ui-egui/examples/windows.rs` (design.md, §§ 1 et 2) : fenêtre principale (case d'ouverture, choix immédiate / différée, compteur partagé et « +1 », compteur d'images, champ, journal, case « modifications non enregistrées » et fermeture interceptée) et seconde fenêtre (compteur d'images, compteur partagé et « +1 », champ, taille et position lues). Vérifier : `cargo build -p ortelia-ui-egui --example windows` réussit, aucune dépendance nouvelle dans `Cargo.lock`, `cargo xtask check-layers` ne signale rien.
- [x] 1.2 Écrire le test d'essai egui_kittest et sa capture (design.md, § 4) : la seconde fenêtre dans l'arbre d'accessibilité, un clic sur son « +1 », `set_embed_viewports(true)`, la capture avec lavapipe. Consigner les résultats.

## 2. Essais à la main

- [x] 2.1 WSLg : la liste d'observations (design.md, § 3), pour les deux formes ; dix ouvertures et fermetures, cinq lancements, comparés à une seule fenêtre. Le porteur du projet fait les essais, je consigne.
- [x] 2.2 Windows natif : la même liste.

## 3. Compte rendu et choix

- [x] 3.1 Écrire `docs/essais/fenetres.md` : conditions, résultats par critère et par environnement, forme d'egui et place de l'état, façon de tester, et recommandation (design.md, § 5), convenue avec le porteur du projet ; l'écrire dans `docs/feuille-de-route-annuaire-design.md`, à l'incrément 17.
- [x] 3.2 Retirer l'exemple et le test d'essai (design.md, § 6). Vérifier : `git diff -- Cargo.toml Cargo.lock crates/ortelia-ui-egui` ne montre rien de l'essai.
- [x] 3.3 Documents : `CLAUDE.md` (état ; table des documents : `docs/essais/fenetres.md`), `docs/feuille-de-route-annuaire-design.md` (avancement de l'incrément 17).

## 4. Vérifications

- [x] 4.1 `/verifier` (`tools/check.sh`) au vert après le retrait du code d'essai.
