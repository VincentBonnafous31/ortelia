# Proposition : contraintes

## Why

La validation intégrée (changement `validation`) signale les règles qui valent pour tout modèle : valeur obligatoire, facettes, identifiant en double, référence non résolue. Les règles propres à un modèle restent sans effet. La classe `Constraint` des fichiers de modèle porte une expression en texte que rien ne lit, et l'éditeur de modèles laisse passer, sans rien dire, une classe super-classe d'elle-même ou une borne inférieure supérieure à la borne supérieure. Le changement `conditions-etendues` a fourni les conditions qui expriment ces règles (`CompareAttributes`, `Cycle`, `Unique`…). Il reste à les déclarer dans les modèles et à les évaluer avec la validation.

Ce changement est le troisième et dernier de l'**incrément 11** de `docs/feuille-de-route-editeur-modeles.md` (« Validation et contraintes »). Critère « Fini quand » de l'incrément : *dans l'éditeur, un nom invalide, une référence obligatoire vidée par une suppression, une classe super-classe d'elle-même et une borne inférieure supérieure à la borne supérieure s'affichent sur l'objet fautif, avec leur sévérité*. Le changement `validation` a rempli les deux premiers points. Celui-ci remplit les deux derniers et termine l'incrément.

Décisions prises le 2026-12-07 :
- le message d'une contrainte est une **clé de libellé** de `app.json`, rendue dans la langue courante ;
- une contrainte peut nommer une **propriété** (`feature`), dont le champ est alors encadré ; sinon le problème porte sur l'objet seul ;
- les références de voisinage d'une condition `Unique` (`among`) deviennent une **liste d'objets**, pour que le métamodèle puisse les décrire (il refuse les attributs multivalués) ;
- les sévérités `WARNING` et `INFO` sont **montrées** comme `ERROR` : marques propres à Ortelia, cadre de la couleur de la sévérité, compteur par sévérité.

## What Changes

- **Contraintes d'une classe** : dans un fichier de modèle, une contrainte (`constraints` d'une classe) a un nom (`name`), une condition contenue (`condition`, polymorphe par `_type_`, l'une des conditions structurées), une sévérité (`severity`, `ERROR` par défaut), une clé de message facultative (`message`) et une propriété facultative (`feature`). **BREAKING** : la clé `expression` disparaît, et les fichiers de modèle passent au **format 0.4**.
- **Vérification à la compilation du modèle** : la condition est vérifiée contre la classe de la contrainte, et `feature` doit nommer un attribut ou une référence de la classe. Deux contraintes de même nom dans une classe et ses super-classes sont refusées. Une erreur cite le fichier, la classe, la contrainte et l'endroit de la condition.
- **Héritage** : une contrainte vaut pour les objets de sa classe et de ses sous-classes.
- **Évaluation par la validation** : une contrainte dont la condition est fausse sur un objet donne un problème, avec la sévérité de la contrainte, sur l'objet et la propriété `feature`, ou sur l'objet seul. La propriété d'un problème devient facultative. Les contraintes sont aussi évaluées sur la copie de travail du formulaire, sauf celles qui contiennent une condition `Unique`, calculées sur le document. Pendant une validation, une condition `Unique` lit un index des voisins, calculé une fois par conteneur.
- **Message** : la clé `message` est un libellé de `app.json`, libre, rendu dans la langue courante (`#clé#` et avertissement de libellé manquant s'il manque). Sans `message`, le problème dit que la contrainte, citée par son nom, n'est pas respectée.
- **`Unique.among`** : une liste d'objets `{ "reference": "classes" }`. **BREAKING** : `app.json` passe au **format 0.16** (aucun exemple n'utilise `among`).
- **Métamodèle** : `metamodel.model.json` décrit les conditions (classe abstraite `Condition`, une classe par genre, `Among`, énuméré `CompareOp`) et la nouvelle forme de `Constraint`. Il déclare ses contraintes :
  - `bornes` (`Feature`, `ERROR`, sur `lowerBound`) : la borne inférieure ne dépasse pas une borne supérieure limitée ;
  - `cycleHeritage` (`Class`, `ERROR`, sur `superClass`) : une classe n'est pas sa propre super-classe, directement ou de proche en proche ;
  - `packageUnique` (`Package`, `ERROR`, sur `name`) : un nom unique parmi les packages voisins ; le nom en double d'une classe ou d'un type n'a pas de contrainte, car l'identifiant en double de la validation intégrée le signale déjà ;
  - `identifiantObligatoire` (`Attribute`, `WARNING`, sur `lowerBound`) : un attribut identifiant devrait être obligatoire.
- **Sévérités montrées** :
  - dans l'arbre et sur l'icône du bandeau, la marque est celle de la sévérité la plus grave : erreur, avertissement ou information. Ce sont des icônes propres à Ortelia ;
  - un champ est encadré de la couleur de sa sévérité la plus grave ;
  - la barre d'état et le bandeau comptent les problèmes par sévérité (`✖ 2 erreurs · ⚠ 1 avertissement`) ;
  - la boîte s'appelle « Problèmes de validation » et marque chaque ligne de sa sévérité ;
  - un problème sans propriété est montré sans libellé de propriété.
- **Éditeur de modèles** : les contraintes et leurs conditions s'affichent dans l'arbre, avec un libellé par genre de condition et une icône, et se modifient dans le formulaire. Les messages des contraintes du métamodèle sont des libellés de `examples/model-editor/app.json`, en français et en anglais.
- **Exemples, schémas et documents** : `formatVersion` à `0.4` dans les fichiers de modèle et à `0.16` dans les `app.json`, JSON Schema régénérés, `CLAUDE.md`, `docs/architecture-couches.md`, `docs/feuille-de-route-editeur-modeles.md` (incrément 11 terminé).

### Hors périmètre

- **Créer une condition dans l'éditeur** : une action `Create` crée une seule classe, et une condition a neuf genres possibles. Un choix de la classe à la création viendra plus tard. On peut modifier une condition existante ou la supprimer.
- **Valeurs par défaut lues par les conditions** : un attribut absent n'a pas de valeur, même s'il a une `defaultValue`. Les contraintes du métamodèle sont écrites en conséquence. Les valeurs par défaut viennent avec l'incrément 12.
- **Message à paramètres** (gabarit citant les valeurs de l'objet) : le message est un texte fixe.
- **Contraintes de l'annuaire** : l'annuaire n'en déclare aucune. La mesure de la validation sur 100 000 personnes est inchangée.
- **Navigation depuis la boîte ou la barre vers l'objet fautif**, **vue des problèmes**, **marque dans la table** : plus tard (`feuille-de-route.md`, pistes).
- **Langage d'expressions en texte** : écarté par la feuille de route.

## Capabilities

### New Capabilities

- `model-constraints` : contraintes déclarées dans les classes d'un modèle (forme, vérification à la compilation, héritage, évaluation en problèmes, message par clé de libellé).

### Modified Capabilities

- `metamodel` : format 0.4 des fichiers de modèle, forme d'une contrainte, métamodèle qui décrit les conditions et déclare ses contraintes.
- `validation` : problèmes des contraintes, propriété facultative d'un problème, sévérités autres qu'`ERROR`, copie de travail.
- `conditions` : `among` en liste d'objets ; conditions déclarées aussi par les contraintes d'un modèle.
- `app-config` : format 0.16.
- `config-schemas` : schéma des fichiers de modèle avec les contraintes et les conditions ; métamodèle conforme.
- `labels` : clé libre du message d'une contrainte, libellé manquant.
- `tree-view` : marque de la sévérité la plus grave.
- `form-view` : bandeau et champs selon la sévérité, problème sans propriété.
- `ui-texts` : compteurs par sévérité, titre et lignes de la boîte, message par défaut d'une contrainte.
- `model-editor` : contraintes du métamodèle signalées, contraintes et conditions dans l'arbre.
- `ui-snapshots` : capture de l'éditeur avec un avertissement.

## Impact

- **`ortelia-model`** : `ConstraintDef` (condition, `feature`, sans `expression`), contraintes vérifiées et compilées par classe, avec l'héritage (`metamodel::compile`), nouvelles erreurs `ModelError`. `MODEL_FORMAT_VERSION` passe à `0.4`. Validation : genre de problème `Constraint`, `Problem.feature` facultatif, sévérité par problème, index de `Unique`. `UniqueDef.among` en objets. Messages `model.ftl`.
- **`ortelia-config`** : `APP_FORMAT_VERSION` passe à `0.16`. Clés libres des messages des contraintes.
- **`ortelia-presentation`** : message d'un problème de contrainte par libellé, libellés manquants, sévérité la plus grave par ligne et pour le bandeau, compteurs, boîte, lignes sans propriété. Catalogues `ui.ftl` et `model.ftl`.
- **`ortelia-ui-egui`** : marques d'avertissement et d'information (`icons/warning.svg`, `icons/info.svg`), couleurs des cadres, barre d'état.
- **Exemples** : `metamodel.model.json` (conditions, contraintes), `editor.model.json`, `annuaire.model.json`, `reseau.model.json` (format 0.4), `examples/model-editor/app.json` (présentations des conditions, libellés, icône), tous les `app.json` (format 0.16).
- **Schémas, tests et captures** : `schemas/*.schema.json` régénérés ; test du métamodèle conforme au schéma ; nouvelle capture `model_editor_constraint_warning`.
- Aucune nouvelle dépendance. La règle des couches est respectée.
