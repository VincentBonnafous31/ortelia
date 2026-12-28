# Proposition : créer un modèle depuis un JSON Schema, dans l'arbre

## Why

Un JSON Schema dit ce qu'un fichier de données ne montre qu'en partie : propriétés obligatoires, bornes, énumérés complets, titres. C'est la suite de la première étape de l'application « réseau de stations météo » (`docs/feuille-de-route.md`). L'essai de l'import JSON a aussi montré que le geste est mal placé : il crée un package, mais se trouve dans le menu Fichier, loin des autres créations du modèle.

## What Changes

- **L'import se fait dans l'arbre.** Le menu contextuel du nœud « Modèle » propose « Nouveau package depuis un fichier JSON ou JSON Schema… », sous « Nouveau package ». L'entrée quitte le menu Fichier, pour le JSON comme pour le JSON Schema.
- **Une seule entrée pour les deux formats.** Ortelia reconnaît un schéma à son contenu, et la boîte « Créer le modèle » dit ce qu'elle a reconnu.
- **Modèle déduit du schéma** : classes, héritage, contenances, énumérés, types de donnée (motif, bornes, longueurs), propriétés obligatoires, valeurs par défaut.
- **Titres repris** : le `title` d'une propriété, d'une définition ou d'une valeur devient le texte de son libellé.
- **Ce qui manque est cité**, en deux listes : le contenu non repris, qu'un fichier ne pourra pas contenir, et les règles non reprises, qu'Ortelia ne vérifiera pas.
- **Texte d'un littéral** : un littéral peut avoir, à côté de son nom, le texte écrit dans les fichiers de données (`literal`, comme dans Ecore). Le littéral `en_cours` se lit et s'écrit alors `en-cours`.
- **BREAKING** : `app.json` au format 0.45, où `ImportModel` agit sur la sélection d'un widget et ne peut plus être citée par la barre de menus ; fichiers de modèle au format 0.10. Pas de migration.

## Capabilities

### New Capabilities

- `json-schema-model` : règles qui tirent un modèle d'un JSON Schema.

### Modified Capabilities

- `model-from-file` : geste dans l'arbre, contenu de la boîte, titres dans les libellés, application reliée à un schéma.
- `app-config` : version 0.45, `ImportModel` action d'un widget.
- `config-schemas` : application de design conforme avec l'action dans l'arbre.
- `file-chooser` : nom de l'entrée qui demande le fichier.
- `model-editor` : menu contextuel du nœud « Modèle ».
- `metamodel` : format 0.10, texte d'un littéral.
- `model-imports` : version citée par une erreur.
- `data-loading`, `data-saving` : un littéral se lit et s'écrit par son texte.

## Impact

- `ortelia-model` : texte d'un littéral, `metamodel.model.json`, format 0.10.
- `ortelia-config` : genre de l'action `ImportModel`, format 0.45.
- `ortelia-service` : lecture d'un schéma dans `model_import` ; lecture et écriture des littéraux.
- `ortelia-presentation` : applicabilité de l'action dans l'arbre, boîte, libellés ; textes dans les deux langues.
- `ortelia-ui-egui` : rien de neuf à dessiner, une liste de plus dans la boîte.
- Application de design, exemples, `test-data/`, schémas et documentation.
- Aucune dépendance nouvelle.

## Fini quand

Dans un dossier vide en mode design, un clic droit sur « Modèle » permet de choisir le schéma du réseau météo et d'obtenir son modèle, avec ses propriétés obligatoires, ses énumérés et ses titres. On ajoute la source d'un fichier conforme au schéma, puis une vue : les données se lisent sans erreur ni problème de validation.

## Hors périmètre

- **Schéma réparti en plusieurs fichiers** : une référence vers un autre fichier ou une adresse est citée, jamais lue ni téléchargée.
- **Listes de valeurs simples** : elles demandent les attributs multivalués, déjà dans la feuille de route.
- **Descriptions** : le métamodèle n'a pas de documentation où les garder.
- **Clés qui ne sont pas des identifiants** (`bom-ref`) : elles attendent la correspondance entre la forme d'un fichier et celle du modèle.
- **Import dans un package** : l'import crée toujours un package neuf, directement sous le modèle.
- **Vérifier un fichier contre un schéma**, ou écrire un JSON Schema depuis un modèle.
