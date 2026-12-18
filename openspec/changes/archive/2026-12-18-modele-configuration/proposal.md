# Proposition : modèle de la configuration

## Why

Le mode design éditera la configuration d'une application comme il édite ses modèles (incrément 18 de `docs/feuille-de-route-annuaire-design.md`). Il faut pour cela un modèle qui décrive le format de `app.json`, comme le métamodèle décrit celui des fichiers de modèle, et la preuve qu'un `app.json` se lit comme ses données, puis se réécrit sans perte. Le changement `format-configuration` a préparé le format ; celui-ci termine l'incrément 18.

## What Changes

- **`app.model.json`**, intégré à Ortelia sous le nom réservé `ortelia:app`, décrit exactement le format de `app.json`. Il importe le métamodèle et partage ses classes de condition.
- **Noms cités en références non contenantes** : textes, icônes, canaux, actions, sources, jeux de présentations, sélecteurs et langues d'un côté ; classes et éléments du modèle de l'application de l'autre. Les chemins (`path`, `data`, `target`, `source` d'un sélecteur, `reference` d'une création) restent du texte.
- **Test de conformité** de ce modèle à `schemas/app.schema.json`, comme pour le métamodèle.
- **`app.json` lu comme des données**, écrit et relu sans perte : les deux `app.json` du dépôt s'ouvrent de la même façon après réécriture.
- **BREAKING : fichiers de modèle au format 0.9.** Une classe peut déclarer `qualified` : le nom écrit de ses objets garde alors toujours celui de leur contenant (`Personne.nom`, et non `nom`). La lecture d'un nom ne change pas. Le métamodèle reçoit la classe abstraite `ModelElement`, qui porte le nom d'une classe, d'une propriété ou d'un littéral.
- **BREAKING : `app.json` au format 0.28.** Une liste vide et une liste absente ont partout le même sens, puisque l'écriture omet une liste vide :
  - `children` d'un arbre, `elements` d'un formulaire et `texts` d'un libellé deviennent facultatifs, vides par défaut ;
  - un `window.menu` vide donne la barre par défaut, comme un `window.menu` absent.
- **Éditeur de configuration d'essai**, construit sans code : l'éditeur de modèles, avec une source de plus pour `app.json`. `cargo xtask config-editor --out <dossier>` l'écrit à côté d'une copie de l'annuaire, pour l'essayer sans toucher au dépôt.

## Capabilities

### New Capabilities

- `configuration-model` : modèle intégré du format de `app.json`, lecture et écriture de `app.json` comme données, éditeur de configuration d'essai.

### Modified Capabilities

- `metamodel` : format 0.9, clé `qualified` d'une classe, classe `ModelElement`.
- `qualified-names` : forme écrite du nom d'un objet d'une classe `qualified`.
- `app-config` : format 0.28, listes facultatives, `window.menu` vide, modèle `ortelia:app` importable.
- `menus` : barre par défaut pour un `window.menu` vide.
- `config-schemas` : conformité de `app.model.json` au schéma, clés facultatives, clé `qualified`.
- `default-values`, `model-analysis`, `model-imports`, `model-editor` : version 0.9 dans les exemples, comportement inchangé.

## Impact

- `ortelia-model` : `builtin/app.model.json`, modèles intégrés importables, clé `qualified`, forme écrite d'un nom, `ModelElement`.
- `ortelia-config` : version du format, listes facultatives, barre de menus vide.
- `ortelia-service` : fichiers de l'éditeur d'essai et son écriture (`test_apps`), derrière la feature `test-support` ; libellés des propriétés `name` dans l'application de design.
- `xtask` : commande `config-editor` ; `ortelia-service` devient une dépendance normale de cet outil.
- `examples/`, `schemas/`, configurations et modèles des tests : nouvelles versions de format.
- Aucune dépendance nouvelle ; état de session et fichiers de données inchangés.
- Documents : `CLAUDE.md`, `docs/architecture-couches.md`, `docs/feuille-de-route-annuaire-design.md`.

**Fini quand** : `app.model.json` se compile ; les deux `app.json` du dépôt (l'annuaire et l'application de design) se lisent comme ses données, s'écrivent et se relisent sans perte, et la configuration relue s'ouvre comme l'originale ; le test de conformité au schéma passe. L'incrément 18 est alors terminé.

**Hors périmètre** :
- la configuration dans la fenêtre de design, l'aperçu de ses modifications, le départ d'un dossier vide : incrément 19 ;
- dans l'éditeur d'essai : icônes des classes de la configuration, actions de création, boîtes de choix des chemins, champs d'une condition typés par leur chemin, erreurs de configuration situées sur les objets ;
- les contraintes propres à la configuration (deux présentations d'une même classe, par exemple), que la vérification de `app.json` continue seule de signaler ;
- relire ou convertir un fichier au format précédent.
