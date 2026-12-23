# Proposition : la configuration éditée dans la fenêtre de design

## Why

L'incrément 19 de l'application 3 (`docs/feuille-de-route-annuaire-design.md`) donne à la fenêtre de design l'édition de `app.json`. Aujourd'hui elle n'édite que les modèles, et le seul éditeur de configuration est une application d'essai, sans création ni suppression, qui ne signale pas les erreurs propres à la configuration. Ce changement est le premier des quatre de l'incrément ; les suivants sont `apercu-configuration`, `chemins-configuration` et `nouvelle-application`.

## What Changes

- **`app.json` dans la fenêtre de design** : l'application de design a une source de plus, `application`, lue depuis le fichier de l'application ouverte. L'arbre montre un nœud « Application » à côté du modèle. Renommer une classe ou un attribut met à jour ce qui les désigne dans la configuration.
- **Une présentation par classe de la configuration** : libellés, icônes et formulaires, repris de l'éditeur d'essai et complétés. L'arbre s'arrête aux sections d'une présentation : les colonnes et le tri d'une table se règlent dans le formulaire de « Table ».
- **Contenu en table** : un champ de contenu peut déclarer le widget `ContentTable`, qui montre une ligne par objet et une colonne par propriété, avec des en-têtes. `app.json` passe au format 0.29. **BREAKING** : le format 0.28 n'est plus lu.
- **Créer et supprimer** les objets de la configuration, par le menu contextuel de l'arbre.
- **Erreurs situées** : la configuration est vérifiée contre le modèle édité à chaque modification appliquée. Chaque erreur ou avertissement est rattaché à l'objet et au champ en cause, parmi les problèmes de validation.
- **Enregistrer** écrit aussi `app.json`. Si la configuration empêcherait l'application de s'ouvrir, une boîte prévient avant d'écrire.
- **Aperçu du modèle** : un problème de la configuration éditée ne le fige pas.
- **Éditeur de configuration d'essai supprimé**, avec la commande `cargo xtask config-editor` : la fenêtre de design le remplace.

## Capabilities

### New Capabilities

- `configuration-editor` : la configuration d'une application éditée dans la fenêtre de design (arbre, formulaires, création et suppression, vérification et problèmes situés, enregistrement).

### Modified Capabilities

- `app-config` : format 0.29, widget `ContentTable`, erreurs et avertissements situés.
- `form-contents` : contenu montré en table.
- `config-schemas` : le widget `ContentTable` dans le schéma.
- `configuration-model` : version 0.29 par défaut ; l'éditeur d'essai et sa commande sont retirés.
- `model-editor` : quatrième source, import de `ortelia:app`, entrée « Recharger la configuration ».
- `imported-models` : l'éditeur ouvert sur son propre modèle charge deux modèles intégrés.
- `model-analysis` : une propriété déclarée deux fois devient un identifiant en double, comme une classe, puisqu'un libellé de la configuration peut la désigner.
- `model-preview` : la configuration éditée ne fige pas l'aperçu.
- `ui-texts` : textes de l'enregistrement d'une configuration en erreur.
- `ui-snapshots` : capture du formulaire d'une table.

## Impact

- `ortelia-config` : widget `ContentTable`, position de chaque erreur et avertissement de la vérification (une centaine de variantes).
- `ortelia-model` : classe `ContentTable` dans `app.model.json`, classe d'un modèle intégré retrouvée par son nom, genre de problème pour la configuration.
- `ortelia-service` : `builtin/design/` (`app.json`, `editor.model.json`, icônes), ouverture de l'application de design avec la configuration ; `test-apps/config-editor/` supprimé.
- `ortelia-presentation` : vérification de la configuration dans l'état de validation, contenu en table, boîtes d'enregistrement ; modules `design` et `preview`, qui supposent que le modèle est la seule source modifiable.
- `ortelia-ui-egui` : dessin d'un contenu en table.
- `xtask` : commande `config-editor` supprimée ; schémas régénérés ; `examples/annuaire/app.json` au format 0.29.
- Aucune dépendance nouvelle.

## Fini quand

- Dans une copie de l'annuaire en mode design, on change l'ordre et la largeur des colonnes de `Personne` dans le formulaire de sa table, on applique, on enregistre : seul `app.json` est écrit, et l'application rouverte montre les nouvelles colonnes.
- Renommer la classe `Personne`, enregistrer, puis rouvrir : l'application s'ouvre, sans éditer de JSON.
- Une colonne dont le chemin ne désigne rien encadre son champ dans le formulaire, et sa ligne dans la table des problèmes y mène.

Ces critères couvrent une partie de ceux de l'incrément 19 ; le reste vient avec les trois autres changements.

## Hors périmètre

- **Aperçu de la configuration** : une modification de `app.json` se voit à la réouverture de l'application (`apercu-configuration`).
- **Choix des chemins** : les chemins des colonnes, des champs et de `data` se saisissent en texte. Ceux des conditions ne se modifient pas (`chemins-configuration`). Renommer un attribut ne les met pas à jour : l'erreur est signalée.
- **Départ de rien, ajout ou retrait d'un modèle, réparation d'une application qui ne s'ouvre pas** (`nouvelle-application`).
- **Ordre** des éléments d'un formulaire et des vues d'un split, et canaux reçus par une vue (`receive`) : montrés, mais pas modifiables, faute de geste pour une référence multiple et pour l'arbre. Incréments 21 et 22.
- **Fichiers des icônes** : un fichier absent ou invalide n'est signalé qu'à l'ouverture (incrément 20).
- Nœuds de regroupement sous « Application » (incrément 20).
