# Proposition : créer un modèle depuis un fichier JSON

## Why

Commencer une application demande de saisir chaque classe et chaque attribut à la main, alors que l'utilisateur a presque toujours un fichier de données sous la main. C'est la première étape de l'application « réseau de stations météo » (`docs/feuille-de-route.md`) : son modèle a une vingtaine de classes, qu'il serait pénible de saisir.

## What Changes

- **« Créer le modèle depuis un fichier JSON… »**, dans le menu Fichier de la fenêtre de design : on choisit un fichier, une boîte montre ce qui a été déduit, et « Créer » ajoute un package au modèle.
- **Modèle déduit des données** : classes, héritage d'après `_type_`, attributs typés, énumérés, listes et contenances. Le modèle créé relit le fichier sans erreur ; il se corrige ensuite dans le mode design.
- **Application reliée** : si la configuration n'a ni classe racine ni source, elle reçoit les deux. Les données du fichier sont alors chargées, prêtes à être montrées par une vue.
- **Ce que le modèle ne sait pas représenter est listé** avant de créer : listes de valeurs simples, valeurs de genres mélangés. La source n'est alors pas déclarée, puisque sa lecture échouerait.
- **BREAKING** : `app.json` au format 0.44 (action de la fenêtre `ImportModel`), sans migration.

## Capabilities

### New Capabilities

- `json-model-deduction` : règles qui déduisent un modèle du contenu d'un fichier JSON.
- `model-from-file` : geste, boîte et effets de la création d'un modèle depuis un fichier, dans la fenêtre de design.

### Modified Capabilities

- `app-config` : version 0.44, action `ImportModel`.
- `config-schemas` : action nouvelle dans le schéma et dans le modèle de la configuration.
- `file-chooser` : demande du fichier dont on crée le modèle.
- `ui-snapshots` : capture de la boîte.

## Impact

- `ortelia-service` : module neuf qui lit le fichier et en déduit un modèle.
- `ortelia-config`, `ortelia-model` : format 0.44, `app.model.json`.
- `ortelia-presentation` : module neuf pour la boîte et la transaction ; textes dans les deux langues.
- `ortelia-ui-egui` : dessin de la boîte.
- Application de design, exemples, `test-data/`, schémas et documentation.
- Aucune dépendance nouvelle.

## Fini quand

Depuis un dossier qui ne contient que `reseau-exemple.json`, on obtient en mode design, sans saisir une classe ni écrire de JSON, un modèle qui lit ce fichier. On enregistre, et l'application se rouvre avec ses données.

## Hors périmètre

- **JSON Schema** : le changement suivant, avec le même geste et la même boîte. XSD et CSV restent dans la feuille de route.
- **Compléter un modèle existant** : l'import ajoute toujours un package neuf, sans toucher aux classes déjà là.
- **Deviner ce qu'un fichier ne dit pas** : unités, identifiants, références non contenantes, attributs obligatoires, classes intermédiaires d'un héritage.
- **Attributs à plusieurs valeurs** : les listes de textes ou de nombres sont signalées, pas reprises.
- **Régler la déduction dans la boîte** : un nom ou un type se corrige ensuite dans l'arbre, les références et la configuration suivant un renommage.
- **Créer des vues** : elles s'ajoutent par le menu de la disposition, comme aujourd'hui.
