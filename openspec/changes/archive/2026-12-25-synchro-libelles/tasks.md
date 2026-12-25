# Tâches

## 1. Format 0.33 (`ortelia-config`, `ortelia-model`)

- [x] 1.1 Action `SyncLabels`, `toolbar` de `ContentTable`, version 0.33 ; `app.model.json` ; annuaire, application de design, configuration de départ et tests convertis ; `cargo xtask gen-schemas`. Tests au vert, dont la conformité du modèle au schéma (D298).
- [x] 1.2 Vérification du bandeau d'un contenu en table, erreur située, messages dans les deux langues ; tests des scénarios d'`app-config`.
- [x] 1.3 Renommage d'un nom dans un gabarit, accolades doublées comprises ; tests (D300).

## 2. Libellés pendant l'édition (`ortelia-presentation`)

- [x] 2.1 Module `label_sync` : libellé créé au premier nom, texte qui suit un renommage, dans la transaction d'Appliquer ; tests des scénarios (D293 à D295).
- [x] 2.2 Suppression : libellés séparés des autres références, annoncés et supprimés ; tests des scénarios de `label-sync` et de `configuration-editor` (D296).
- [x] 2.3 Noms suivis dans les gabarits ; tests, dont un gabarit partagé (D300).

## 3. Problèmes signalés (`ortelia-presentation`)

- [x] 3.1 Textes à traduire et message d'une contrainte sans texte ; messages dans les deux langues ; tests, dont l'aperçu qui n'est pas figé (D299).

## 4. Synchronisation à la demande

- [x] 4.1 Écarts entre le modèle et les libellés, imports compris ; tests des scénarios (D297).
- [x] 4.2 Action `SyncLabels`, état de la boîte, cases, transaction, textes dans les deux langues ; tests des scénarios (D297, D298).
- [x] 4.3 Bandeau d'un contenu en table et boîte dans `ortelia-ui-egui` ; tests egui_kittest (D298, D301).
- [x] 4.4 Application de design : action, bandeau et libellés ; capture `design_sync_labels`, et captures existantes qui changent, regardées avant d'être versionnées.

## 5. Bout en bout et documentation

- [x] 5.1 Test : libellés d'élément de l'annuaire supprimés, synchronisés, enregistrés, rouverts.
- [x] 5.2 `CLAUDE.md`, `docs/architecture-couches.md` (D293 à D301), feuille de route.

## 6. Vérification

- [x] 6.1 `/code-review` sur le diff, `/simplify`, puis `/verifier` (`tools/check.sh`) au vert.
- [x] 6.2 Test manuel par le porteur du projet : dans une copie de l'annuaire en mode design, créer, renommer et supprimer un attribut, synchroniser, ajouter une langue, renommer un attribut cité par un gabarit, puis enregistrer et rouvrir.
