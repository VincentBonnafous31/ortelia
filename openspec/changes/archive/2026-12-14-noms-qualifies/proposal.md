# Proposition : noms qualifiés

## Why

Aujourd'hui, le nom d'une classe, d'un énuméré ou d'un type de donnée doit être unique dans tous les packages d'une application. Une référence non contenante, de son côté, désigne sa cible par un identifiant unique dans toute sa classe cible. Ces deux règles sont écrites deux fois : dans la compilation des modèles et dans la résolution des liens du Store. Or le métamodèle décrit exactement les fichiers de modèle : le `"superClass": "Personne"` que compile le modèle et celui que résout le Store dans l'éditeur sont le même texte.

Deux modèles ne peuvent donc pas déclarer chacun une classe `Personne`. C'est ce que demande l'incrément 16 de `docs/feuille-de-route-annuaire-design.md` (« Plusieurs modèles : imports et noms qualifiés »), avant les imports, qui rendront fréquents les noms en double d'un modèle à l'autre.

Ce changement est le premier des trois de l'incrément 16 :
1. `noms-qualifies` : celui-ci ;
2. `imports` : les imports entre fichiers de modèle ;
3. les imports chargés dans l'espace de travail de l'éditeur.

Il répond à la partie du critère « Fini quand » de l'incrément qui ne dépend pas des imports : **deux packages ont chacun une classe `Personne`, désignées sans ambiguïté, et le modèle se compile** ; dans l'éditeur, les références vers chacune se résolvent, se montrent et s'enregistrent sans ambiguïté.

## What Changes

- **Une seule règle de nommage**, dans `ortelia-model`, pour la compilation des modèles et pour les références des données :
  - **nom complet** d'un objet : les identifiants de ses contenants qui en ont un, du plus lointain au plus proche, puis le sien, séparés par `.` (`annuaire.Personne`, `annuaire.Personne.nom`). Pour un modèle, ce sont les packages, imbriqués ou non, puis le nom de la classe, de l'énuméré ou du type de donnée. Rien n'est déclaré : le format des fichiers de modèle ne change pas.
  - **résolution** d'un nom lu : l'objet dont c'est exactement le nom complet ; sinon le seul objet dont le nom complet finit par `.` suivi de ce nom (un nom simple, ou partiellement qualifié comme `rh.Personne`). Un nom qui convient à plusieurs objets est **ambigu** : il ne désigne rien et il est signalé, jamais lié au hasard.
  - **doublon** : deux objets désignables par une même référence qui ont le même nom complet. Deux objets de même nom simple sous deux contenants identifiés différents ne sont plus un doublon.
  - **forme écrite** : le plus court suffixe du nom complet qui désigne la cible sans ambiguïté, recalculé depuis la cible à chaque écriture.
- **Compilation des modèles** : la super-classe, le type d'un attribut, le type d'une référence et le type de base d'un type de donnée se résolvent par cette règle, dans les deux espaces de noms actuels (classes d'un côté ; types de base, énumérés et types de donnée de l'autre). Un nom ambigu est une erreur de compilation. Deux déclarations de même nom complet restent une erreur (`DuplicateClass`, `DuplicateType`). Les types de base ont leur nom pour nom complet.
- **Store** : les références non contenantes se résolvent par cette règle. L'écriture d'une référence, l'identifiant montré d'une cible (libellé, gabarit, colonne, champ) et le doublon d'identifiant de la validation la suivent. Une référence non résolue parce qu'ambiguë est signalée par un problème qui cite les noms complets des candidats.
- **Données** : le `_type_` lu se résout par la règle parmi les classes du modèle ; le `_type_` écrit est le nom le plus court de la classe.
- **`app.json`** : les noms de classe (racine, présentations, formulaires, actions, sélecteurs, conditions `InstanceOf`…) et les clés de libellé (`Personne`, `Personne.nom`, `SituationFamiliale.MARIE`) se résolvent par la règle ; `rh.Personne.nom` lève une ambiguïté. Un nom de classe ambigu est une erreur de configuration ; une clé ambiguë, un avertissement.
- **Mesure** : `table-bench` garde ses seuils (validation et écriture de 100 000 personnes, qui ne sont pas désignables) ; le coût de l'index des noms croît avec le nombre d'objets désignables et la profondeur de leurs contenants identifiés, qui dépasse rarement quatre.
- Les fichiers actuels, aux noms tous uniques, se lisent, se compilent et se réécrivent à l'identique : aucun changement de version de format.

## Hors périmètre

- Les imports entre fichiers de modèle, et le **périmètre** dans lequel un nom est cherché (le modèle et ceux qu'il importe, comme en Java) : changement `imports`. Ici, un nom est cherché parmi tous les modèles compilés ensemble, ou dans tout le document.
- Les modèles importés chargés en lecture seule dans l'éditeur (sources dynamiques).
- Un réglage d'unicité globale d'un identifiant : une contrainte `Unique` le demandera si le besoin apparaît.
- Les chemins des conditions (`path`), qui désignent des propriétés depuis une classe et non des objets par leur nom : inchangés.

## Capabilities

### New Capabilities
- `qualified-names` : nom complet d'un objet, résolution par le plus court suffixe, ambiguïté, doublon et forme écrite ; règle commune aux modèles, aux données et à la configuration.

### Modified Capabilities
- `metamodel` : résolution des noms par la règle (« Résolution des noms »), erreur d'un nom ambigu, classes de même nom dans deux packages acceptées.
- `object-references` : résolution à l'ouverture et écriture par la règle ; référence montrée par la forme écrite de sa cible.
- `validation` : identifiant en double par le nom complet ; référence non résolue parce qu'ambiguë, avec ses candidats.
- `data-loading` : `_type_` résolu par la règle.
- `data-saving` : `_type_` écrit sous la forme la plus courte.
- `labels` : clés résolues par la règle, clé ambiguë signalée.
- `model-editor` : deux classes `Personne` dans deux packages du modèle édité.

## Impact

- `ortelia-model` : nouveau module de nommage (noms complets, index des suffixes, forme écrite) ; `metamodel/compile.rs` (tables des noms) ; `Model` (nom complet d'une classe et d'un type, recherche d'un nom) ; `store/links.rs` (index, résolution, doublons, écriture) ; `validation` (problème d'une référence ambiguë) ; messages `model.ftl` et `data.ftl`.
- `ortelia-config` : recherches des noms de classe (`check.rs`, `form.rs`, `chooser.rs`) et des clés de libellé (`labels.rs`) ; erreurs et avertissements nouveaux, messages `config.ftl`.
- `ortelia-service` : lecture et écriture de `_type_` et des références (`json.rs`).
- `ortelia-presentation` : identifiant montré d'une cible (libellés, colonnes, champs), recalculé à la révision ; `table-bench`.
- Aucun changement de format : fichiers de modèle 0.7, `app.json` 0.23. Aucun changement de JSON Schema.
