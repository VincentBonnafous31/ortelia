# Proposition : conditions étendues

## Why

Les contraintes du métamodèle prévues à l'incrément 11 ne s'écrivent pas avec les conditions structurées d'aujourd'hui (`Compare`, `IsSet`, `And`, `Or`, `Not`). Celles-ci ne savent que comparer un attribut de l'objet à une valeur écrite dans `app.json`. Or il faut :
- une borne inférieure au plus égale à la borne supérieure : comparer deux attributs de l'objet ;
- une classe qui n'est pas sa propre super-classe, directement ou de proche en proche : suivre une référence jusqu'à revenir à l'objet ;
- un nom unique parmi les classes, énumérés et types de donnée d'un package : unicité d'un attribut parmi des objets voisins ;
- une condition sur l'objet désigné (le type d'un attribut, la super-classe), et le test de la classe d'un objet.

Les conditions sont aujourd'hui définies, vérifiées et évaluées hors du modèle : définies et vérifiées dans `ortelia-config`, évaluées dans `ortelia-presentation`. Les fichiers de modèle ne peuvent donc pas s'en servir, et la validation, qui est dans `ortelia-model`, ne peut pas les évaluer.

Ce changement est le deuxième des trois de l'**incrément 11** de `docs/feuille-de-route-editeur-modeles.md` (« Validation et contraintes »). L'étape « Contraintes » de la feuille de route est coupée en deux changements :
- **`conditions-etendues`** (celui-ci) : les conditions passent dans `ortelia-model` et gagnent leurs nouvelles formes, utilisables dès maintenant dans les règles d'icône de `app.json` ;
- **`contraintes`** : les contraintes déclarées dans les fichiers de modèle (format 0.4), évaluées par la validation, et celles du métamodèle.

Critère « Fini quand » de l'incrément : *dans l'éditeur, un nom invalide, une référence obligatoire vidée par une suppression, une classe super-classe d'elle-même et une borne inférieure supérieure à la borne supérieure s'affichent sur l'objet fautif, avec leur sévérité*. Les deux premiers points sont remplis par `validation`. Ce changement fournit les conditions qui exprimeront les deux derniers ; `contraintes` les affichera.

## What Changes

- **Conditions dans `ortelia-model`** : leur définition (types lus par serde), leur vérification contre une classe et leur évaluation sur un objet passent de `ortelia-config` et `ortelia-presentation` à un module `condition` de `ortelia-model`. La configuration vérifie les conditions de `app.json` en appelant ce module, et la présentation les évalue par lui. Le comportement des conditions existantes ne change pas.
- **Chemins pointés** : la clé `path` de `Compare` et de `IsSet` accepte un chemin à travers des références simples, contenantes ou non (`superClass.abstract`, `type.name`). Chaque maillon est vérifié à l'ouverture. Une référence multiple dans un chemin est refusée. Un maillon vide ou non résolu rend le chemin sans valeur, et la condition fausse.
- **Nouvelles conditions**, polymorphes par `_type_` comme les autres :
  - `CompareAttributes` : compare deux attributs (`path` et `other`, deux chemins) par un opérateur (`op`). Les deux sont du même type, et un ordre ne compare que des nombres ou des dates. Fausse si l'un des deux n'a pas de valeur ;
  - `InstanceOf` : vraie si l'objet, ou celui que désigne `path`, est de la classe `class` ou d'une de ses sous-classes ;
  - `Unique` : vraie si aucun objet voisin n'a la même valeur de l'attribut `path`. Les voisins sont les objets contenus par le conteneur de l'objet dans les références nommées par `among` ; par défaut, la référence qui contient l'objet ;
  - `Cycle` : vraie si suivre le chemin `path` de référence en référence, depuis l'objet, ramène à l'objet.
- **Copie de travail** : l'évaluation lit les valeurs de l'objet dans une copie de travail quand on lui en donne une, comme la validation d'un objet. Le changement `contraintes` s'en servira pour le formulaire. Les règles d'icône lisent le document.
- **Erreurs de vérification** : elles sont données par `ortelia-model`. Une erreur cite ce qui est fautif et l'endroit de la condition. La configuration les reprend sous une seule erreur, qui cite la présentation et la condition. Nouveaux messages, en français et en anglais, pour les nouvelles vérifications (maillon inconnu, liste dans un chemin, types différents, classe inconnue, référence de `among` inconnue, cycle impossible…).
- **`app.json` au format 0.15** : les nouvelles conditions et les chemins pointés y sont permis. Les exemples passent au format 0.15. JSON Schema régénérés.
- **Documents** : `CLAUDE.md`, `docs/architecture-couches.md` (conditions dans le modèle), `docs/feuille-de-route-editeur-modeles.md` (étape « Contraintes » coupée en deux changements, avancement).

### Hors périmètre

- **Contraintes déclarées dans les fichiers de modèle** (classe `Constraint` portant une condition, fichiers au format 0.4, classes des conditions dans le métamodèle), leur évaluation par la validation, la marque des avertissements et des informations, et les contraintes du métamodèle : changement `contraintes`.
- **Listes dans un chemin** (« un des attributs », « tous les littéraux ») : aucune contrainte prévue ne le demande.
- **Langage d'expressions en texte** : écarté par la feuille de route ; l'essai S2 ne se fera que si un calcul de valeurs l'impose.
- **Coût de `Unique` sur un grand nombre de voisins** : l'évaluation parcourt les voisins de l'objet. Le changement `contraintes` décidera s'il faut un index pendant la validation du document. Les règles d'icône n'évaluent que les lignes dessinées.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `conditions` : conditions définies, vérifiées et évaluées par le modèle ; chemins pointés ; conditions `CompareAttributes`, `InstanceOf`, `Unique` et `Cycle` ; évaluation avec une copie de travail ; erreurs de vérification.
- `app-config` : format 0.15 de `app.json`.
- `config-schemas` : schéma des conditions avec les nouveaux genres.

## Impact

- **`ortelia-model`** : nouveau module `condition` (définitions avec dérivation `JsonSchema` derrière la feature `json-schema`, vérification, évaluation, erreurs `ToUserMessage`, exemples de messages).
- **`ortelia-config`** : le module `condition` disparaît ; les règles d'icône appellent la vérification du modèle ; les cinq erreurs de condition de `ConfigError` deviennent une seule ; `APP_FORMAT_VERSION` passe à `0.15`.
- **`ortelia-presentation`** : le module `condition` disparaît ; l'icône d'un objet évalue par le modèle ; catalogues `config.ftl` et `model.ftl` (messages des conditions).
- **Exemples, tests et schémas** : `formatVersion` à `0.15` partout ; `schemas/app.schema.json` régénéré.
- Aucune nouvelle dépendance. La règle des couches est respectée : le modèle ne dépend de rien de nouveau.
