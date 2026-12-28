## 1. Crate vide

- [x] 1.1 Retirer `ortelia-expr` du workspace, de `ortelia-service` et de la table des couches ; adapter le test de la règle « même niveau »
- [x] 1.2 Mettre à jour `AGENTS.md`, `docs/architecture.md` et `openspec/config.yaml`

## 2. ortelia-model

- [x] 2.1 Découper `metamodel/compile.rs` et ses tests
- [x] 2.2 Découper `document/tests.rs`

## 3. ortelia-config

- [x] 3.1 Découper `app.rs` et sortir les erreurs dans `error.rs`
- [x] 3.2 Découper `check.rs`
- [x] 3.3 Découper `tests/app.rs` en modules d'un même exécutable de test

## 4. ortelia-presentation

- [x] 4.1 Découper `form.rs`
- [x] 4.2 Découper `lib.rs`
- [x] 4.3 Ranger les tests de la racine dans `src/tests/`, et découper les deux plus longs

## 5. ortelia-ui-egui

- [x] 5.1 Ranger les tests de la racine dans `src/tests/`

## 6. Vérification

- [x] 6.1 Comparer les lignes de code avant et après, l'API publique et le nombre de tests ; aucun fichier au-dessus de 2 000 lignes
- [x] 6.2 Mettre à jour `docs/developpement.md` (place des tests), `docs/feuille-de-route.md` et `docs/historique.md`
- [x] 6.3 Relire le diff, simplifier, passer `tools/check.sh` et le test de fumée
- [x] 6.4 Essai à la main : l'annuaire s'ouvre, s'édite, et le mode design fonctionne
