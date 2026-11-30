# Proposition : métamodèle décrit avec lui-même

## Why

L'éditeur de modèles (application 2) éditera les fichiers de modèle comme des données dont le modèle est le métamodèle, `examples/model-editor/metamodel.model.json`. Aujourd'hui, ce fichier se lit mais ne se compile pas (`Enum.literals` est un attribut multivalué, que le compilateur refuse), et même compilé il ne pourrait pas lire les fichiers de modèle : leur clé `$schema` serait une clé inconnue, et le métamodèle accepte des clés que le format refuse. C'est l'incrément 7 de la feuille de route (`docs/feuille-de-route.md`), préalable à l'ajout et à la suppression de personnes (incrément 8) puis à l'éditeur de modèles (incréments 9 à 11).

Critère « Fini quand » de l'incrément : le métamodèle se compile ; `annuaire.model.json`, `reseau.model.json` et `metamodel.model.json` se lisent comme des données du métamodèle, s'enregistrent, et se relisent sans perte, le modèle relu se compilant comme l'original.

## What Changes

- **BREAKING** Fichiers de modèle au format 0.2 :
  - les littéraux d'un énuméré sont des objets : `"literals": [{ "name": "MARIE" }, …]` au lieu de `["MARIE", …]` ;
  - un énuméré n'a plus de clé `baseType` (elle n'était pas utilisée : un littéral est rangé par sa position) ;
  - la sévérité d'une contrainte n'admet que `ERROR`, `WARNING` et `INFO` ;
  - la clé `$schema` n'est plus acceptée.
- **BREAKING** `app.json` au format 0.10 : la clé `$schema` n'est plus acceptée. Un chemin relatif vers `schemas/` ne vaut plus rien dès que l'application est copiée ou déployée dans un autre dossier (c'est déjà le cas des applications écrites par `cargo xtask gen-data`). La validation reste celle qu'Ortelia fait à l'ouverture, avec ses messages traduits ; les schémas JSON ne servent qu'à l'éditeur de texte.
- Dans le dépôt, l'éditeur de texte associe les fichiers à leur schéma par leur nom (`.vscode/settings.json` : `app.json`, `*.model.json`), sans chemin dans les fichiers.
- Le métamodèle est réécrit pour décrire exactement le format 0.2 : nouvelle classe abstraite `Type` (le nom), dont héritent `DataType` et `Enum` ; `Enum` contient ses `EnumLiteral` et n'hérite plus des restrictions d'un type de données ; `DataType.baseType` obligatoire ; sévérité d'une contrainte par l'énuméré `Severity`.
- Le métamodèle se compile, et les trois fichiers de modèle des exemples se lisent comme des données du métamodèle (racine `Model`, source de cible `/`), s'enregistrent et se relisent avec les mêmes objets, et le modèle compilé depuis un fichier réécrit est le même que depuis l'original.
- Un test de garde compare le métamodèle au schéma généré des fichiers de modèle (`schemas/model.schema.json`) : mêmes clés pour chaque classe, clés obligatoires et listes en accord avec les bornes. La CI échoue dès que le format et le métamodèle divergent.
- Exemples, `cargo xtask gen-data` (qui recopie `app.json` et le modèle de l'annuaire), schémas regénérés et tests mis à jour au nouveau format.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `metamodel` : format 0.2 des fichiers de modèle (littéraux en objets, plus de `baseType` sur un énuméré, sévérité d'une contrainte limitée à trois valeurs, `$schema` refusé) ; nouvelles exigences : métamodèle décrit avec lui-même, fichiers de modèle lus, enregistrés et relus comme des données du métamodèle.
- `app-config` : format 0.10, la clé `$schema` n'est plus acceptée.
- `config-schemas` : la clé `$schema` disparaît du schéma de `app.json` ; les exemples ne déclarent plus leur schéma, l'éditeur de texte du dépôt les y associe par leur nom ; nouvelle exigence : métamodèle conforme au schéma des fichiers de modèle (test de garde).

## Impact

- `ortelia-model` : types de lecture des fichiers de modèle (`ModelFile`, `EnumDef`, un type pour un littéral, sévérité d'une contrainte en énuméré, plus de `$schema`), version attendue `0.2`, tests ; test de garde.
- `ortelia-config` : `AppFile` sans `$schema`, version attendue `0.10`, tests.
- `ortelia-service` : tests de lecture, d'enregistrement et de relecture des trois fichiers de modèle comme données du métamodèle.
- `ortelia-presentation`, `ortelia-ui-egui` : modèles et `app.json` écrits dans les tests, au nouveau format.
- `xtask` : schémas regénérés ; `gen-data` recopie des fichiers sans `$schema`.
- `examples/` : `annuaire.model.json`, `reseau.model.json`, `metamodel.model.json` (réécrit) et `app.json` au nouveau format ; `schemas/` regénérés ; `.vscode/settings.json` ajouté.
- Documents : `CLAUDE.md` (section des schémas JSON, exemples), `docs/architecture-couches.md` (décision sur le métamodèle décrit avec lui-même et sur `$schema`).

## Hors périmètre

- Les attributs multivalués : toujours refusés par le compilateur ; ils feront l'objet d'un changement à part, avec leur dessin dans la table et le formulaire, quand une application en aura besoin.
- Une application de l'éditeur de modèles (`examples/model-editor/app.json`), l'arbre et le formulaire d'un modèle : incrément 9. Cet incrément se vérifie par des tests.
- La vérification des références par nom (`superClass`, `type`, `refersTo`) et la déclaration des types de base dans le métamodèle : incrément 10.
- Les contraintes du métamodèle et leur évaluation : incrément 11.
- L'identité octet pour octet d'un fichier de modèle réécrit : les exemples restent écrits à la main, sous forme compacte ; l'enregistrement les met en page à la façon d'Ortelia.
- Une validation des fichiers par les schémas JSON dans l'exécutable.
