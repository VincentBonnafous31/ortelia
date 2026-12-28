# Tâches

## 1. Format 0.46 (`ortelia-config`, `ortelia-model`)

- [x] 1.1 `FileChooserDef`, version 0.46, classe `FileChooser` d'`app.model.json`, `cargo xtask gen-schemas` ; `examples/`, `test-data/`, application de design et tests convertis.
- [x] 1.2 Vérification de l'extension et de l'attribut décrit, erreurs situées et messages dans les deux langues ; tests des scénarios d'`app-config` et de `config-schemas`.

## 2. Demande et réponse (`ortelia-presentation`)

- [x] 2.1 Bouton d'un champ qui cite un sélecteur de fichier, actif ou grisé ; tests des scénarios de `form-view`.
- [x] 2.2 Demande : filtre, son nom d'après l'extension, dossier de départ ; tests des scénarios de « Demande du fichier d'un champ » et de `ui-texts`.
- [x] 2.3 Réponse dans la copie de travail, annulation, objet qui n'est plus montré ; `written_path` déplacée ; tests des scénarios de « Réponse pour un champ », dans une ligne de contenu aussi.

## 3. Interface et fenêtre de design

- [x] 3.1 Demande sans filtre dans `ortelia-ui-egui` ; test avec la boîte remplacée.
- [x] 3.2 Application de design : sélecteur `fichier-json`, descripteur de `File`, formulaire, libellés et entrée de création du nouveau genre ; tests des scénarios de `configuration-editor` ; captures qui changent, regardées avant d'être versionnées.

## 4. Documentation

- [x] 4.1 `docs/guide-utilisation.md` (fichier d'une source, sélecteurs), `docs/architecture.md` et `docs/historique.md`.

## 5. Vérification

- [x] 5.1 `/code-review` sur le diff, `/simplify`, puis `/verifier` (`tools/check.sh`) au vert.
- [x] 5.2 Essai à la main par le porteur du projet, sous Windows : importer un JSON Schema, ajouter la source d'un fichier conforme par le bouton, appliquer, enregistrer et rouvrir ; choisir aussi un fichier hors du dossier.
