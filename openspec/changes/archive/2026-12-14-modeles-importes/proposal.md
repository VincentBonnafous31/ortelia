## Why

Depuis le changement `imports`, un fichier de modèle déclare les modèles dont il utilise les types. Mais l'éditeur de modèles ne charge que le modèle édité : les classes d'un modèle importé ne sont pas dans son document. Ouvert sur `editor.model.json`, qui importe le métamodèle, l'éditeur montre donc `Model` et `BaseType` comme des références non résolues. La liste « Type » et la boîte de choix des classes ne proposent pas les classes importées, et l'analyse d'un modèle édité ne suit pas l'import d'un fichier.

C'est le troisième et dernier changement de l'incrément 16 de `docs/feuille-de-route-annuaire-design.md` (« Plusieurs modèles : imports et noms qualifiés »), après `noms-qualifies` et `imports`. L'incrément se termine quand : *l'éditeur ouvre `editor.model.json`, qui importe le métamodèle ; les classes importées y sont visibles en lecture seule et proposées dans les listes, sans référence non résolue ; deux packages ont chacun une classe `Personne`, désignées sans ambiguïté, et le modèle se compile.* Ce changement livre la partie qui reste : les modèles importés chargés, en lecture seule, dans l'espace de travail de l'éditeur.

C'est aussi le premier cas des sources dynamiques (piste de `docs/feuille-de-route.md`) : une source dont le nombre de fichiers vient des données. Le mode design s'en servira pour la liste des modèles d'une application (incrément 17).

## What Changes

- **Source des modèles importés** : un nouveau genre de source, `ModelImports`, suit une source `File` qui lit un modèle (clé `of`). Elle remplit sa branche, une liste, d'un objet `Model` par fichier atteint par les imports de ce modèle, de proche en proche : fichier relatif au fichier qui importe, ou modèle intégré par son nom réservé (`ortelia:metamodel`), chacun une seule fois. Elle est toujours en lecture seule, jamais écrite, jamais modifiée, et absente de l'état de session.
- **Recalcul** : l'ensemble des modèles importés se recalcule à l'ouverture, à Nouveau, Ouvrir et Recharger de la source suivie, quand elle change d'emplacement (Enregistrer sous), et après chaque transaction qui change le texte de ses imports. Seuls les fichiers qui entrent sont lus, ceux qui sortent sont retirés, les autres gardent leurs objets. Sans emplacement de la source suivie, seuls les noms réservés se chargent.
- **Vrais périmètres dans l'analyse** : la présentation passe à l'analyse, pour chaque import des modèles du document, le modèle chargé qu'il désigne ou l'erreur de son chargement. Chaque modèle du document voit alors ses déclarations et celles de ses imports directs, comme à l'ouverture d'une application, et l'éditeur signale « non importé » comme elle. Un import introuvable, illisible, d'une autre version ou qui ferme un cycle est un problème sur l'objet `Import`. Un modèle intégré chargé comme donnée n'est pas compilé une seconde fois.
- **Cibles visibles** : la liste d'une référence non contenante simple et les lignes choisissables d'une boîte de choix ne proposent, pour un objet d'un modèle, que les cibles de ce modèle, de ses imports directs, ou hors de tout modèle (les types de base). La valeur actuelle reste montrée. Rien ne change pour une application sans modèle d'Ortelia dans son document.
- **Nom du fichier dans l'arbre** : la ligne de l'objet qui tient l'entrée d'une source à plusieurs fichiers est suivie du nom de son fichier tel qu'il est écrit dans l'import, entre parenthèses : `Modèle (ortelia:metamodel)`.
- **`app.json` au format 0.25** : genre de source `ModelImports` (clés `id`, `of`, `target`, `label`), vérifié contre le modèle (source suivie `File` d'un modèle d'Ortelia, cible liste de modèles). **BREAKING** : `app.json` au format 0.25.
- **Éditeur de modèles** : `editor.model.json` déclare `ImportedModels` (liste `models` de `Model`) et la référence `Workspace.imported`. `app.json` déclare la source `modeles-importes` (`/imported/models`, suit `modele`), le nœud « Modèles importés » de l'arbre après les types de base, et la boîte de choix des classes depuis l'espace de travail, qui propose les classes du modèle édité et celles de ses imports directs.

## Capabilities

### New Capabilities
- `imported-models` : source des modèles importés (genre `ModelImports`) : modèles chargés de proche en proche depuis une source suivie, recalcul, lecture seule, correspondance des imports vers les modèles chargés et erreurs de chargement.

### Modified Capabilities
- `app-config` : format 0.25 ; genre de source `ModelImports` et sa vérification ; une action de source ne peut pas citer une source `ModelImports`.
- `model-analysis` : imports d'un modèle édité reliés aux modèles chargés (périmètre de chaque modèle, erreur d'un import en problème) ; modèle intégré chargé comme donnée compilé une fois.
- `form-editing` : cibles proposées par la liste d'une référence limitées aux cibles visibles.
- `object-chooser` : lignes choisissables limitées aux cibles visibles.
- `tree-view` : nom du fichier après la ligne d'une entrée d'une source à plusieurs fichiers.
- `model-editor` : source des modèles importés, nœud « Modèles importés », boîte de choix des classes depuis l'espace de travail ; fin de l'incrément (l'éditeur ouvert sur `editor.model.json`, sans référence non résolue).
- `ui-snapshots` : capture de l'éditeur avec les modèles importés.

## Hors périmètre

- Modifier un modèle importé depuis l'éditeur : il est en lecture seule (le mode design éditera plusieurs modèles à la fois, incrément 17).
- Recharger un modèle importé changé sur le disque par un autre programme : il est relu quand l'ensemble des imports change, ou quand la source suivie est rechargée.
- Choisir le fichier d'un import dans la boîte du système, et récrire les chemins des imports quand le modèle est enregistré ailleurs.
- Les sources dynamiques générales (plusieurs fichiers pour une même définition de source, pour d'autres données que des modèles) : un genre générique viendra avec un second cas.
- Annuler et refaire : le recalcul est une transaction comme Recharger, qu'Annuler devra rejouer quand il existera.

## Impact

- `ortelia-config` : `SourceDef::ModelImports` (`ModelImportsSourceDef`), vérification de `of` et de la cible, erreurs, version 0.25 ; schéma `app.schema.json` régénéré.
- `ortelia-model` : `metamodel::load` (parcours des imports réutilisable pour un modèle du document), `analysis` (correspondance des imports, périmètres, problème d'un import, modèle intégré chargé comme donnée), visibilité d'une cible depuis un objet.
- `ortelia-service` : état d'une source à plusieurs fichiers (entrées, correspondance des imports), opération de recalcul, lecture d'un fichier de modèle en un objet d'une liste, ouverture.
- `ortelia-presentation` : déclenchement du recalcul après une transaction, après Nouveau, Ouvrir, Recharger et Enregistrer sous ; correspondance passée à la validation ; candidats d'une liste et lignes d'une boîte de choix filtrés ; nom du fichier dans l'arbre ; messages des erreurs d'import en problèmes.
- `examples/model-editor` : `editor.model.json`, `app.json`. Capture d'images nouvelle. Les autres applications (annuaire) ne changent que de version de format.
- Documentation : `CLAUDE.md`, `docs/architecture-couches.md` (décisions), `docs/feuille-de-route-annuaire-design.md` (incrément 16 terminé), `docs/feuille-de-route.md` (sources dynamiques).
