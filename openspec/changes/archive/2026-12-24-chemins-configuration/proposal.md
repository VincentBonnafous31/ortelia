# Proposition : les chemins de la configuration se choisissent et suivent les renommages

## Why

Dans la fenêtre de design, les chemins de `app.json` (colonnes, champs, données d'une vue, branche d'une source, conditions) sont des textes. Hors des conditions, il faut les taper sans aide. Dans une condition, ils ne peuvent pas être donnés : le champ n'est pas modifiable, et sa boîte part du conteneur de l'objet montré, qui n'est la bonne classe que pour les contraintes d'un modèle. Renommer un attribut laisse aussi les chemins d'avant, ce qui fige l'aperçu. Ce changement est le troisième des quatre de l'incrément 19 (`docs/feuille-de-route-annuaire-design.md`).

## What Changes

- **Point de départ d'un sélecteur** : un sélecteur peut déclarer des origines (`origins`) au lieu d'une source : on remonte depuis l'objet du champ jusqu'au premier objet d'une classe citée, puis on suit un chemin de références.
- **Chemin de données** : une troisième forme de réponse, `DataPath`, écrit `/annuaire/personnes`, ou `/` pour la racine.
- **Chemins de la configuration choisis** : tout chemin de `app.json` a son bouton de choix, qui ne propose que les propriétés utiles à ce champ. Hors des conditions, la saisie au clavier reste possible.
- **Conditions de la configuration typées** : valeur, opérateurs et cases des littéraux selon l'attribut désigné, comme dans une contrainte.
- **Renommage suivi** : renommer un attribut ou une référence met à jour, dans la même modification, les chemins qui passent par lui, dans la configuration comme dans les contraintes. Cela remplace la décision inverse de la feuille de route.
- **BREAKING** : `app.json` passe au format 0.30. Comme pour les formats précédents, il n'y a pas de migration.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `app-config` : `origins` et réponse `DataPath` d'un sélecteur, format 0.30.
- `configuration-model` : version par défaut d'une application, chemins qui suivent un renommage appliqué.
- `object-chooser` : objet source trouvé par les origines, réponse en chemin de données, valeurs qui suivent un renommage.
- `typed-comparisons` : classe de contexte d'une condition de la configuration.
- `model-editor` : boîtes des conditions communes au modèle et à la configuration.
- `configuration-editor` : chemins choisis, conditions typées, renommage suivi.
- `config-schemas` : `origins`, `source` facultative et `DataPath` dans le schéma.
- `model-analysis`, `ui-snapshots` : exemples qui renommaient un attribut cité, désormais supprimé.
- `model-preview`, `design-mode` : renommer un attribut cité ne fige plus l'aperçu ; leurs exemples d'aperçu figé changent.

## Impact

- `ortelia-config` : `ChooserDef`, vérification des sélecteurs, erreurs ; `schemas/app.schema.json`.
- `ortelia-model` : `app.model.json` (classe de plus, littéral de plus).
- `ortelia-presentation` : modules `chooser`, `form`, `form::typing`, application d'un formulaire ; messages dans les deux langues.
- `ortelia-service` : `app.json` de l'application de design (sélecteurs, jeux, descripteurs, libellés).
- `ortelia-ui-egui` : aucun changement attendu hors tests ; le bouton existe déjà dans une ligne et dans un contenu en table.
- `examples/annuaire/app.json` : version du format.
- Aucune dépendance nouvelle.

## Fini quand

- Dans l'annuaire en mode design, on ajoute une colonne et une condition `visible` sans taper de chemin, et l'on choisit les données d'une table dans la boîte.
- Renommer `prenom` se voit aussitôt dans la fenêtre principale, sans erreur ni aperçu figé, et l'application enregistrée se rouvre sans erreur.

## Hors périmètre

- **Gabarits de libellé** : un nom écrit entre accolades (`{prenom}`) n'est pas suivi ; renommer cet attribut fige encore l'aperçu (incrément 20).
- **Suppression** : un chemin qui cite une propriété supprimée reste, en erreur sur son champ.
- **Classe d'une présentation changée** : ses chemins ne sont pas corrigés.
- **Réglages de l'utilisateur** : une colonne dont l'attribut est renommé reprend la largeur déclarée.
- **Départ de rien, ajout d'un modèle, réparation** (`nouvelle-application`).
