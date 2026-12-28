# Tâches

## 1. Déduction (`ortelia-service`)

- [x] 1.1 Module `model_import` : lecture en flux d'un fichier JSON vers les observations par classe ; tests sur de courts textes, dont `_type_` en fin d'objet et une clé tardive.
- [x] 1.2 Classes, héritage et réunions, dans l'ordre de la conception ; tests des scénarios de « Classe d'un objet », « Contenance d'un objet », « Objets de même forme » et « Héritage d'après `_type_` ».
- [x] 1.3 Types des attributs, par les conversions du lecteur, et énumérés ; tests des scénarios de « Type d'un attribut », « Énuméré » et « Nom d'un énuméré ».
- [x] 1.4 Racine, contenu écarté, clés à vérifier, erreurs et journal ; tests des scénarios restants de `json-model-deduction`.
- [x] 1.5 Test « le modèle relit son fichier » sur `reseau-exemple.json`, `personnes.json` et des fichiers tirés au hasard dans le test.

## 2. Format 0.44 (`ortelia-config`, `ortelia-model`)

- [x] 2.1 Action `ImportModel`, version 0.44, `app.model.json`, `cargo xtask gen-schemas` ; application de design, `examples/`, `test-data/` et tests convertis ; tests des scénarios d'`app-config` et de `config-schemas`.

## 3. Boîte et création (`ortelia-presentation`)

- [x] 3.1 Fragment du package par le `Builder`, dans `ortelia-service` ; test, depuis la fenêtre de design (`ortelia-presentation`), qu'il redonne le même `PackageDef` une fois relu dans le document.
- [x] 3.2 Action, demande de fichier et fichier illisible ; tests des scénarios de « Créer un modèle depuis un fichier », de « Fichier illisible » et de `file-chooser`.
- [x] 3.3 État de la boîte, noms proposés et vérifiés, textes dans les deux langues ; tests des scénarios de « Contenu de la boîte », « Noms proposés » et « Noms refusés ».
- [x] 3.4 Transaction : package, libellés, racine et source, sélection ; tests des scénarios de « Modèle créé » et « Application reliée au fichier ».
- [x] 3.5 Test de bout en bout : d'un dossier qui ne contient que `reseau-exemple.json` à une table des stations, enregistrée puis rouverte.

## 4. Interface (`ortelia-ui-egui`) et application de design

- [x] 4.1 Dessin de la boîte ; tests egui_kittest, dont le focus et le nom vidé.
- [x] 4.2 Action et entrée du menu Fichier, libellés dans les deux langues ; capture `design_import_model`, et captures existantes qui changent, regardées avant d'être versionnées.

## 5. Mesure et documentation

- [x] 5.1 Temps de la déduction sur un fichier généré de 500 Mo, comparé à sa lecture ; résultat noté dans `docs/developpement.md` s'il est utile.
- [x] 5.2 `docs/guide-utilisation.md` (créer un modèle depuis un fichier), `docs/architecture.md`, `docs/feuille-de-route.md` et `docs/historique.md`.

## 6. Vérification

- [x] 6.1 `/code-review` sur le diff, `/simplify`, puis `/verifier` (`tools/check.sh`) au vert.
- [x] 6.2 Essai à la main par le porteur du projet : dans un dossier qui ne contient qu'une copie de `reseau-exemple.json`, créer le modèle, corriger une classe et un type, ajouter une vue des stations, enregistrer et rouvrir.
