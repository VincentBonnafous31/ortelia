# Proposition : format de la configuration

## Why

L'incrément 18 (`docs/feuille-de-route-annuaire-design.md`) décrira le format de `app.json` par un modèle, `app.model.json`, pour que le mode design édite la configuration comme il édite les modèles. Quelques parties du format ne se décrivent pas avec le métamodèle : des listes de textes ou de nombres, des clés de libellé qui contiennent un point, deux genres de même nom. Et l'incrément 19 part d'une application vide, que le format refuse aujourd'hui. Ce changement refond ces parties ; `app.model.json` vient dans le changement suivant, `modele-configuration`.

## What Changes

`app.json` passe au format 0.27. **BREAKING** : le format 0.26 n'est plus lu, sans migration, comme aux versions précédentes.

- **Langues en objets** : `"languages": [{ "code": "fr" }, { "code": "en" }]`.
- **Deux genres de libellé**, chacun avec ses textes par langue, à la place d'un groupe par langue :
  - `ElementLabel` nomme un élément du modèle, désigné par la règle des noms qualifiés (`Personne.nom`). Sa clé facultative `class` donne à une sous-classe son propre libellé d'une propriété héritée ;
  - `TextLabel` porte un texte désigné par une clé (`action-ajouter-personne`) : titre, action, menu, source, groupe, gabarit, valeur décrite, message d'une contrainte.
- **Point refusé dans la clé d'un texte** : les clés actuelles prennent un tiret (`menu.fichier` devient `menu-fichier`). Les messages des contraintes du métamodèle suivent, sans changement du format des modèles.
- **Poids sur l'enfant d'un split** : `weight`, facultatif, sur la vue ou le split, à la place de la liste `weights` de leur parent. Un enfant sans poids reçoit la moyenne de ceux de ses voisins.
- **`MenuSeparator`** remplace `Separator` dans les menus. L'élément de formulaire garde `Separator`.
- **Application vide permise** : `model`, `model.root` et `window.content` deviennent facultatifs. Sans contenu, la fenêtre est vide, avec sa barre de menus. Une source, une vue ou une autre déclaration qui a besoin d'un modèle ou d'une racine absents est une erreur qui le dit.
- **Conversion** de l'annuaire, de l'application de design et des applications des tests. Rien ne change à l'écran : les captures d'images restent identiques, sauf celle de la contrainte `bornes`, dont le champ « Message » montre la clé renommée `contrainte-bornes`.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `app-config` : format 0.27, langues, poids d'un enfant, séparateur de menu, modèle, racine et contenu facultatifs.
- `labels` : deux genres de libellé, désignation d'un élément, textes par clé, doublons, textes que rien ne cite.
- `app-context` : ouverture d'une application sans modèle ou sans racine.
- `app-launch` : `--design` sur une application sans modèle.
- `design-mode` : bascule grisée sans modèle, application sans racine éditée.
- `window-layout` : parts calculées depuis le poids de chaque enfant, fenêtre sans contenu.
- `menus`, `actions` : séparateur de menu.
- `config-schemas` : clés et genres du format 0.27.
- `ui-language`, `class-presentations`, `form-view`, `object-labels`, `model-constraints`, `model-editor`, `ui-texts` : exemples dans la nouvelle forme, comportement inchangé.

## Impact

- `ortelia-config` : types de lecture, vérification, table des libellés, erreurs et avertissements.
- `ortelia-model` : résolution du nom d'un élément, modèle vide, document sans racine ; clés des messages du métamodèle.
- `ortelia-service` : ouverture et reconstruction sans modèle ou sans racine ; `app.json` de l'application de design.
- `ortelia-presentation` : recherche des libellés par élément, disposition facultative, textes Fluent des nouvelles erreurs.
- `ortelia-ui-egui` : fenêtre sans contenu.
- `examples/annuaire/app.json`, `schemas/app.schema.json`, textes de configuration des tests.
- Aucune dépendance nouvelle ; format des fichiers de modèle (0.8) et de l'état de session inchangés.
- Documents : `CLAUDE.md`, `docs/architecture-couches.md`, `docs/feuille-de-route-annuaire-design.md`.

**Fini quand** : l'annuaire et l'application de design sont au format 0.27 et s'ouvrent comme avant, sans avertissement, captures d'images comprises ; un `app.json` réduit à son identité, ses langues et une fenêtre sans contenu s'ouvre sur une fenêtre vide. La première partie de l'incrément 18 est alors faite.

**Hors périmètre** :
- `app.model.json`, son test de conformité, la lecture et l'écriture de `app.json` comme données, l'essai d'un éditeur de configuration : `modele-configuration` ;
- ouvrir un dossier sans `app.json`, entrer en mode design sans modèle, réparer une application qui ne s'ouvre pas : incrément 19 ;
- relire ou convertir un `app.json` au format 0.26 ;
- changer les désignations du modèle restées en texte (chemins `path`, `data` et `target`, `owner` et `reference` d'une création).
