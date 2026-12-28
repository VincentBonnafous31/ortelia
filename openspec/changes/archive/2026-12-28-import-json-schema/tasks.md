# Tâches

## 1. L'import dans l'arbre

- [x] 1.1 `ortelia-config` : `ImportModel` demande un widget, format 0.45, application de design, `examples/`, `test-data/`, schéma et tests convertis ; tests des scénarios d'`app-config` et de `config-schemas`.
- [x] 1.2 `ortelia-presentation` : l'action s'applique au modèle édité, sélectionné seul, et part du menu contextuel de l'arbre ; tests des scénarios de « Créer un modèle depuis un fichier », « Import proposé dans l'arbre », de `file-chooser` et de `model-editor`, avec l'import JSON existant.
- [x] 1.3 Entrée retirée du menu Fichier et nommée dans les deux langues ; test egui_kittest du clic droit sur « Modèle », et captures qui changent, regardées avant d'être versionnées.

## 2. Texte d'un littéral

- [x] 2.1 `ortelia-model` : clé `literal`, textes dans `EnumType`, texte en double refusé, `metamodel.model.json`, format 0.10, `cargo xtask gen-schemas` ; modèles du dépôt convertis ; tests des scénarios de `metamodel` et de `model-imports`.
- [x] 2.2 `ortelia-service` : lecture et écriture par le texte ; tests des scénarios de `data-loading` et de `data-saving`, dont un aller-retour.
- [x] 2.3 Application de design : libellé et formulaire du champ ; test qu'un littéral modifié dans le formulaire s'enregistre et se relit.

## 3. Lecture d'un schéma (`ortelia-service`)

- [x] 3.1 Arbre JSON qui garde l'ordre des clés, et reconnaissance d'un schéma ; tests des scénarios de « Schéma reconnu ».
- [x] 3.2 Références, `allOf`, racine et erreurs ; tests des scénarios de « Références du schéma » et « Racine du schéma ».
- [x] 3.3 Classes, héritage, alternatives et noms ; tests des scénarios de « Classe d'une définition », « Classe d'un objet décrit sur place », « Héritage dans un schéma » et « Alternatives sans `_type_` ».
- [x] 3.4 Types, énumérés, types de donnée, bornes et valeurs par défaut ; `package_fragment` écrit ce qu'il ignorait (bornes, valeurs par défaut, types de donnée, textes des littéraux) ; tests des scénarios de « Type d'un attribut du schéma », « Énuméré du schéma » et « Présence et nombre ».
- [x] 3.5 Contenu et règles non repris, titres, journal ; tests des scénarios restants de `json-schema-model`.
- [x] 3.6 Tests sur `schemas/model.schema.json`, dont le modèle lit `annuaire.model.json`, et sur `schemas/app.schema.json`.

## 4. Boîte et création (`ortelia-presentation`, `ortelia-ui-egui`)

- [x] 4.1 Genre du fichier, règles non reprises, raisons nouvelles et noms proposés, dans les deux langues ; tests des scénarios de « Contenu de la boîte » et « Noms proposés ».
- [x] 4.2 Titres dans les libellés, et classe racine sans source ; tests des scénarios de « Modèle créé » et « Application reliée à un schéma ».
- [x] 4.3 Test de bout en bout : d'un dossier vide et d'un schéma du réseau écrit dans le test, à une table des stations d'un fichier conforme, enregistrée puis rouverte.

## 5. Documentation

- [x] 5.1 `docs/guide-utilisation.md` (import dans l'arbre, schéma, texte d'un littéral), `docs/architecture.md`, `docs/feuille-de-route.md` et `docs/historique.md`.

## 6. Vérification

- [x] 6.1 Essai sur les schémas publics de l'exploration, hors du dépôt : aucun ne fait échouer la lecture, et ce qui manque est bien cité.
- [x] 6.2 `/code-review` sur le diff, `/simplify`, puis `/verifier` (`tools/check.sh`) au vert.
- [ ] 6.3 Essai à la main par le porteur du projet : importer un fichier JSON puis un JSON Schema depuis le nœud « Modèle », ajouter la source d'un fichier conforme et une vue, enregistrer et rouvrir. Essai arrêté à la demande du porteur du projet : import d'un JSON Schema, source d'un fichier conforme, enregistrement et réouverture essayés ; import d'un fichier JSON depuis le nœud « Modèle » non essayé à la main, couvert par les tests.
