# Tâches : essai de la boîte de choix de fichier

Les commandes `cargo` se lancent dans WSL2 avec `CARGO_TARGET_DIR=~/target/ortelia`, sauf la compilation Windows (PowerShell, `target\` du dépôt). Le travail se fait sur la branche `essai-boite-fichier`, créée depuis `main`.

## 1. Programme d'essai

- [x] 1.1 Ajouter `rfd` 0.18 (features par défaut : portail XDG et Wayland) et `pollster` au `Cargo.toml` racine, en dépendances de développement de `ortelia-ui-egui` ; écrire l'exemple `crates/ortelia-ui-egui/examples/file_dialog.rs` (design.md, § 1) : quatre boutons sync et async, case « attachée à la fenêtre », filtres, dossier et nom de départ, dernier résultat, compteur d'images, bouton « Clic ». Vérifier : `cargo build -p ortelia-ui-egui --example file_dialog` réussit, `cargo tree -p ortelia -i rfd` ne trouve pas `rfd`, `cargo xtask check-layers` ne signale rien.
- [x] 1.2 Compilation et dépendances (design.md, § 3) : compilation sous Windows (PowerShell), Clippy pour la cible Windows, `cargo tree -d -p ortelia-ui-egui` comparé à `main`, paquets système demandés. Consigner les résultats pour le compte rendu.

## 2. Essais à la main

- [x] 2.1 WSLg : la liste d'observations (design.md, § 2), d'abord sans rien installer, puis avec `zenity`, puis avec le portail si nécessaire. Le porteur du projet fait les essais, je consigne.
- [x] 2.2 Windows natif : la même liste.
- [x] 2.3 Bac à sable Windows : non essayé, à la demande du porteur du projet (la boîte est celle de l'Explorateur, fournie par le système ; voir le compte rendu).

## 3. Compte rendu et choix

- [x] 3.1 Écrire `docs/essais/boite-fichier.md` : conditions (versions, environnements), compilation et dépendances, résultats par environnement et par observation, choix (version et features de `rfd`, appel synchrone ou asynchrone, `set_parent`), recommandation pour `sources` ou repli (design.md, §§ 4 et 5). Si le choix est le repli egui, en convenir avec le porteur du projet et l'écrire dans `docs/feuille-de-route-editeur-modeles.md`.
- [x] 3.2 Retirer l'exemple, `rfd` et `pollster` (design.md, § 6). Vérifier : `git diff main -- Cargo.toml Cargo.lock crates/ortelia-ui-egui` est vide.
- [x] 3.3 Documents : `CLAUDE.md` (état ; table des documents : `docs/essais/boite-fichier.md`), `docs/feuille-de-route-editeur-modeles.md` (avancement de l'incrément 12), `docs/architecture-couches.md` (place de la boîte de choix de fichier, choix de l'essai).

## 4. Vérifications

- [x] 4.1 `/verifier` (`tools/check.sh`) au vert après le retrait du code d'essai.

## Workflow follow-up

- Commit sur la branche `essai-boite-fichier` et pull request, à la demande du porteur du projet.
- Archivage du changement (`/openspec-archive-change`), sans spécification à fusionner.
