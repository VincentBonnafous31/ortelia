## Why

Aujourd'hui, une application liste à plat tous ses fichiers de modèle dans `model.files` de `app.json`, compilés d'un bloc, et chaque nom est cherché dans tous ces fichiers. Un modèle ne dit donc pas de quels autres modèles il dépend : `editor.model.json` utilise `Model` et `BaseType` du métamodèle sans le déclarer, et une application qui réunit deux modèles indépendants voit leurs noms se gêner. C'est le deuxième changement de l'incrément 16 de `docs/feuille-de-route-annuaire-design.md` (« Plusieurs modèles : imports et noms qualifiés »), après `noms-qualifies` : le mode design tiendra la liste des modèles d'une application à partir de son modèle racine et de ses imports (incrément 17).

L'incrément se termine quand : *l'éditeur ouvre `editor.model.json`, qui importe le métamodèle ; les classes importées y sont visibles en lecture seule et proposées dans les listes, sans référence non résolue ; deux packages ont chacun une classe `Personne`, désignées sans ambiguïté, et le modèle se compile.* Ce changement en livre la première partie : `editor.model.json` importe le métamodèle, et l'éditeur de modèles s'ouvre par lui seul. Le chargement des modèles importés dans l'espace de travail de l'éditeur vient au troisième changement.

## What Changes

- **Imports d'un fichier de modèle** : un fichier de modèle déclare les modèles dont il utilise les types, par une liste `imports` d'objets `{ "model": … }` (un objet plutôt qu'un texte : le métamodèle refuse les attributs multivalués). Un import est un chemin relatif au fichier qui importe, ou un nom réservé d'un modèle intégré à Ortelia (`ortelia:metamodel`). **BREAKING** : fichiers de modèle au format 0.8.
- **Chargement à partir d'un modèle racine** : le chargement suit les imports de proche en proche, charge chaque fichier une seule fois (même fichier désigné par deux chemins, même modèle intégré importé deux fois), et compile les fichiers importés avant ceux qui les importent. Erreurs : import introuvable ou illisible, nom réservé inconnu, cycle d'imports, version d'un fichier importé ; toutes les erreurs de lecture de tous les fichiers atteints sont rendues.
- **Périmètre d'un nom, comme en Java** : dans un fichier de modèle, une super-classe, le type d'un attribut ou d'une référence, le type de base d'un type de donnée et la classe d'une condition `InstanceOf` se cherchent parmi les déclarations du fichier et celles des fichiers qu'il importe directement, par la règle des noms qualifiés. Deux classes `Personne` de deux modèles ne gênent pas un fichier qui n'en importe qu'un. Un nom déclaré dans un modèle chargé mais non importé est signalé comme tel. Les doublons restent cherchés parmi tous les modèles chargés, et le `_type_` des données et les noms de `app.json` voient toujours tous les modèles chargés.
- **`app.json` cite son seul modèle racine** : `"model": { "file": "annuaire.model.json", "root": "Racine" }` remplace la liste `files`. `file` est un chemin relatif au dossier de `app.json` ou un nom réservé. **BREAKING** : `app.json` au format 0.24.
- **Métamodèle** : la classe `Model` a la liste de contenance `imports` d'objets `Import` (attribut obligatoire `model`) ; valeur par défaut de `Model.formatVersion` à `0.8`.
- **Analyse des modèles du document** : les imports d'un modèle édité sont convertis comme le reste ; un modèle intégré importé est compilé avec lui, et le modèle édité voit ses noms.
- **Exemples** : `editor.model.json` importe `ortelia:metamodel`, et l'éditeur de modèles cite `editor.model.json` seul ; tous les fichiers de modèle et `app.json` des exemples passent aux nouveaux formats. Dans l'éditeur, l'arbre d'un modèle montre ses imports avant ses packages (libellé `Import : {model}`, icône dessinée pour Ortelia), et « Nouveau > Nouvel import » en crée un.

## Capabilities

### New Capabilities
- `model-imports` : imports entre fichiers de modèle (déclaration, chargement depuis un modèle racine, identité d'un fichier, ordre de compilation, erreurs d'import, périmètre des noms d'un fichier).

### Modified Capabilities
- `metamodel` : format 0.8 ; lecture d'un modèle réparti sur plusieurs fichiers par les imports ; erreurs de lecture de tous les fichiers atteints ; métamodèle intégré importé par son nom réservé ; package `ortelia` réservé pour les fichiers d'une application atteints par les imports ; classe `Import` du métamodèle.
- `app-config` : format 0.24, `model.file` à la place de `model.files`, nom réservé d'un modèle intégré dans `model.file`.
- `qualified-names` : noms de la configuration résolus parmi tous les modèles chargés, le modèle racine et ses imports de proche en proche (le périmètre d'un fichier de modèle est dans `model-imports`).
- `model-analysis` : imports d'un modèle édité convertis ; modèle intégré importé compilé avec le modèle édité.
- `default-values` : valeur par défaut de `Model.formatVersion` à `0.8`.
- `model-editor` : l'éditeur cite `editor.model.json`, qui importe le métamodèle ; imports montrés dans l'arbre et créés par le menu.

## Hors périmètre

- Les modèles importés chargés dans l'espace de travail de l'éditeur, en lecture seule (troisième changement de l'incrément) : ici, l'analyse d'un modèle édité ne suit pas l'import d'un fichier, dont les types restent inconnus pour elle ; seul un modèle intégré importé est compilé avec lui.
- Le choix d'un fichier importé dans une boîte du système, et la mise à jour des chemins d'imports quand un modèle est enregistré ailleurs (Enregistrer sous).
- Les imports transitifs pour les noms : un fichier qui utilise un type d'un modèle importé par un de ses imports doit l'importer lui-même.
- Les cycles d'imports, refusés et non pris en charge.
- La migration automatique des fichiers des versions précédentes : il n'y en a pas, comme pour les autres formats.

## Impact

- `ortelia-model` : `metamodel::file` (`ModelFile.imports`, `ImportDef`), `metamodel` (chargement par les imports, ordre et identité des fichiers, nouvelles erreurs de chargement, version 0.8), `metamodel::compile` (périmètre de chaque fichier, erreur d'un nom non importé), `condition::check` (classe d'un `InstanceOf` cherchée dans le périmètre), `analysis` (conversion des imports, modèle intégré importé), `message` et exemples des messages.
- `ortelia-config` : `ModelSection` (`file` au lieu de `files`), version 0.24.
- `ortelia-service` : ouverture d'une application par le modèle racine ; lecture d'un fichier importé relatif à celui qui l'importe, identité par le chemin canonique.
- `ortelia-presentation` : messages des nouvelles erreurs (`model.ftl`, français et anglais) ; tests qui écrivent un `app.json` ou un fichier de modèle.
- `schemas/` régénérés ; `examples/` (tous les `*.model.json`, les deux `app.json`, icône `import` de l'éditeur) ; `crates/ortelia-model/builtin/problems.model.json` ; `table-bench` ; `docs/architecture-couches.md`, `docs/feuille-de-route-annuaire-design.md`, `CLAUDE.md`.
