# Proposition : un seul nœud pour les présentations, avec la table des classes

## Why

Dans l'arbre de la fenêtre de design, chaque présentation est un nœud, qu'il faut créer, puis rattacher à une classe, avant d'en remplir les sections une à une, vides au départ. Rien ne dit quelles classes du modèle n'en ont pas, ni ce que chacune déclare. Ce changement est le quatrième et dernier de l'incrément 21, « Présentations par classe » (`docs/feuille-de-route-annuaire-design.md`).

## What Changes

- **Un seul nœud « Présentations »** sous « Application », sans enfant, à la place d'un nœud par présentation.
- **Son formulaire est la table des classes du modèle** : une ligne par classe, qu'elle ait une présentation ou non, avec une case par section (libellé, icône, arbre, formulaire, table). Cocher une case crée la présentation si besoin ; une présentation à qui il ne reste rien disparaît à Appliquer.
- **Les sections de la classe sélectionnée** se règlent sous la table, dans les quatre onglets d'aujourd'hui.
- **Une section cochée est déjà remplie** : elle est écrite telle qu'elle s'applique, copiée de la classe mère ou du jeu parent dont la classe la tient, sinon déduite du modèle. C'est la génération d'une présentation par défaut.
- **Un jeu de présentations** montre la même table dans son formulaire, et n'a plus d'enfant dans l'arbre.
- **BREAKING** `app.json` au format 0.40, sans migration : `presentations` est un objet obligatoire, qui tient la liste dans `items` (`"presentations": {}` sans présentation). Le widget `ContentTable` a une clé facultative de plus, `rowPer`, et le widget `ContentForm` une clé facultative, `prefill`.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `presentation-editor` : nœud unique, table des classes, sections préremplies.
- `form-contents` : contenu en table à une ligne par objet désigné, cases dans les cellules, formulaire de la ligne sélectionnée.
- `app-config` : format 0.40, `presentations` en objet, clés `rowPer` et `prefill`.
- `config-schemas` : ces clés dans le schéma.
- `configuration-editor` : arbre de la configuration, créations proposées.
- `model-preview` : le scénario de la configuration en erreur, dont l'exemple n'est plus possible (aucune présentation ne naît sans classe).
- `new-application` : contenu de départ.
- `ui-snapshots` : capture de la table des classes.

## Impact

- `ortelia-config`, `ortelia-model` : `PresentationsDef`, positions des erreurs (`presentations.items[2].table`), deux clés de widget, `app.model.json` (classe `Presentations`), copie d'un objet dans un brouillon, schéma.
- `ortelia-presentation` : copie préparée d'un contenu, lignes par classe, section préremplie (module `prefill`).
- `ortelia-ui-egui` : cases et formulaire de la ligne dans une table de contenu.
- `ortelia-service` : application de design, contenu de départ d'une application neuve.
- `examples/annuaire/app.json` et les applications d'essai des tests, au nouveau format.
- Aucune dépendance nouvelle.

## Fini quand

Dans une copie de l'annuaire en mode design, on décoche toutes les cases des trois classes et applique, puis on refait leurs présentations sans JSON, en partant des sections générées. Après Enregistrer, l'application se rouvre à l'identique.

## Hors périmètre

- Une case pour le comportement des champs : c'est une liste, réglée dans son onglet.
- Le formulaire d'une sélection multiple et la liste d'attributs d'un requêteur : ils attendent les fonctions qu'ils régleraient.
- Créer d'un geste les sections de plusieurs classes.
- Montrer dans la table une section héritée ou déduite : une case ne dit que ce que `app.json` déclare.
