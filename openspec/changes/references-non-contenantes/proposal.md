# Proposition : références non contenantes

## Why

Dans l'éditeur de modèles, la super-classe d'une classe, le type d'un attribut ou d'une référence et le type de base d'un type de donnée sont des textes (`"superClass": "Feature"`) : renommer la classe `Personne` laisse `"type": "Personne"` dans la référence `personnes` d'`Annuaire`, et le modèle enregistré ne se compile plus. Le système n'a qu'une sorte de référence, la contenance ; il lui manque la référence qui désigne un objet sans le contenir, comme une référence `containment: false` d'Ecore.

Ce changement est le premier des trois de l'**incrément 10** de `docs/feuille-de-route-editeur-modeles.md` (« Références non contenantes ») : les références non contenantes, leurs liens dans le Store et les types de base en objets. Il remplit le premier point du critère « Fini quand » de l'incrément : *renommer la classe `Personne` met à jour le type de la référence `personnes` d'`Annuaire` dans le fichier enregistré*. Les deux autres points viennent avec les changements suivants : `choix-reference` (la super-classe et le type d'un attribut se choisissent dans une liste) et `suppression-designee` (supprimer une classe utilisée nomme les objets qui la désignent et laisse le choix).

## What Changes

- **Fichiers de modèle au format 0.3** (**BREAKING** : le format 0.2 est refusé, sans migration, comme à chaque version) :
  - une référence déclare `containment` (`true` par défaut) : à `false`, elle désigne un objet de sa classe cible sans le contenir. Elle peut être simple ou multiple ;
  - la clé `refersTo` d'un attribut disparaît ;
  - la classe cible d'une référence non contenante MUST avoir un attribut `identifier` (hérités compris), stocké comme un texte : c'est par lui que la référence désigne sa cible.
- **Données inchangées dans les fichiers** : une référence non contenante s'écrit par l'identifiant de sa cible (`"superClass": "Feature"`), une liste par un tableau d'identifiants. `annuaire.model.json` et `reseau.model.json` ne changent pas ; seul `metamodel.model.json` change.
- **Liens dans le Store** : une référence non contenante est un lien vers un objet, ou, faute de cible, une référence **non résolue** qui garde son identifiant, comme un proxy d'EMF. Un lien ne contient pas : supprimer la cible ne supprime pas l'objet qui la désigne.
- **Résolution à l'ouverture**, une fois, après la lecture de toutes les sources : un identifiant est cherché parmi les objets de la classe cible et de ses sous-classes, toutes sources confondues. Un identifiant introuvable, ou porté par plusieurs objets, donne un diagnostic de la source qui contient la référence, et la référence reste non résolue. Il n'y a pas de nouvelle résolution avant la réouverture.
- **Suppression d'une cible** : les références qui la désignaient deviennent non résolues et gardent son dernier identifiant ; rien n'est perdu à l'enregistrement. (La boîte qui laisse le choix vient avec `suppression-designee`.)
- **Enregistrement** : une référence s'écrit par l'identifiant actuel de sa cible, ou par l'identifiant gardé si elle est non résolue. Un renommage est suivi par toutes les références ; changer l'identifiant d'une cible rend modifiée toute source qui contient une référence vers elle.
- **Sources en lecture seule** : clé `readOnly` d'une source. Une source en lecture seule n'est jamais écrite ni comptée modifiée ; ses objets ne sont pas modifiables (champs désactivés, aucune création ni suppression dans sa branche ou dans les objets qui la tiennent).
- **`app.json` au format 0.14** (**BREAKING**) : la clé `readOnly` d'une source ; une référence non contenante est acceptée là où un attribut est montré (libellé et gabarit de libellé d'une présentation, colonne d'une table, champ d'un formulaire, condition `IsSet`), et refusée là où une contenance est attendue (cible d'une source, données d'une vue, enfants d'un arbre, référence d'une création, `Compare`).
- **Référence montrée par l'identifiant de sa cible**, dans les libellés, les cellules et les champs, et par l'identifiant gardé quand elle est non résolue. Son champ est non modifiable : le choix dans une liste vient avec `choix-reference`. Le formulaire déduit du modèle montre les références non contenantes après les attributs.
- **Une source simple garde son objet** : l'objet d'une source dont la cible est une référence simple n'est pas supprimable, comme la racine.
- **Éditeur de modèles** :
  - `metamodel.model.json` passe au format 0.3 : `Class.superClass`, `Attribute.type`, `Reference.type` et `DataType.baseType` deviennent des références non contenantes, `Reference` reçoit l'attribut `containment`, `Attribute.refersTo` disparaît ;
  - un second fichier de modèle, `editor.model.json`, propre à l'éditeur et hors du format des fichiers de modèle, déclare la racine `Workspace` (le modèle édité et les types de base) et la classe `BaseType` (un `Type` sans type de base) ;
  - **types de base en objets**, comme `EString` dans Ecore : `String`, `Int`, `Float`, `Boolean`, `Date` et `DateTime` sont des `BaseType` lus de `base-types.json`, fourni avec l'éditeur, par une source en lecture seule. Le type d'un attribut et le type de base d'un type de donnée désignent ainsi un type de base, un type de donnée ou un énuméré du modèle ;
  - `app.json` : racine `Workspace`, source `modele` de cible `/model`, source `types-de-base` de cible `/baseTypes/types` en lecture seule ; arbre depuis la racine, trois niveaux dépliés ; libellés et icônes de l'espace de travail, des types de base et d'un type de base.
- **Schémas** : `schemas/model.schema.json` et `schemas/app.schema.json` régénérés ; le test qui compare le métamodèle au schéma traite les références non contenantes (obligatoires selon leur borne inférieure).
- **Captures** : `model_editor` et `model_editor_light` mises à jour (racine de l'espace de travail, types de base).
- **Documents** : `CLAUDE.md`, `docs/architecture-couches.md` (liens et résolution, sources en lecture seule), `docs/feuille-de-route-editeur-modeles.md`.

### Hors périmètre

- **Choix d'une référence dans une liste** (cibles par leur libellé et leur icône, entrée vide) : changement `choix-reference`.
- **Boîte de suppression d'un objet désigné** (nommer les objets qui le désignent, annuler ou vider leurs références) : changement `suppression-designee`.
- **Nouvelle résolution en cours de session** (une référence non résolue qui retrouve une cible créée ou renommée après l'ouverture) : pas avant la validation de l'incrément 11.
- **Borne inférieure d'une référence non contenante** : une référence obligatoire vide n'est pas signalée à la lecture ; la validation de l'incrément 11 le fera.
- **Chemins à plusieurs pas** (`type.name`) dans les gabarits, les colonnes et les conditions, et `Compare` sur une référence.
- **Identifiants qualifiés** (`annuaire.Personne`) : les identifiants sont cherchés dans toute l'application, comme les noms de classes le sont déjà dans un modèle.
- **Valeur par défaut d'un attribut absent** : comme aujourd'hui pour `upperBound`, un attribut absent du fichier est montré vide ; la case `Contenance` d'une référence sans clé `containment` est donc montrée indéterminée (`—`), sans dire qu'elle vaut `true`. Les valeurs par défaut (`defaultValue`) viennent avec l'incrément 11.
- **Tables et arbres sur une référence non contenante** (lister les objets désignés) : plus tard.

## Capabilities

### New Capabilities

- `object-references` : références non contenantes : identifiant d'une cible, liens et références non résolues dans le Store, résolution à l'ouverture et ses diagnostics, suppression d'une cible, écriture par l'identifiant actuel et sources modifiées par un renommage, référence montrée par l'identifiant de sa cible.
- `read-only-sources` : sources en lecture seule : jamais écrites ni comptées modifiées, objets non modifiables, ni création ni suppression dans leur branche ou dans les objets qui la tiennent.

### Modified Capabilities

- `metamodel` : format 0.3, clé `containment` des références, plus de `refersTo`, identifiant obligatoire de la cible d'une référence non contenante ; métamodèle décrit avec lui-même au format 0.3 et fichier `editor.model.json` ; fichiers de modèle lus comme données dans un espace de travail avec les types de base.
- `data-loading` : lecture d'une référence non contenante (un identifiant, un tableau d'identifiants ou `null`).
- `data-saving` : clés d'un objet (références non contenantes comprises).
- `app-config` : format 0.14, clé `readOnly` d'une source, références non contenantes acceptées ou refusées selon l'endroit.
- `conditions` : `IsSet` sur une référence non contenante, `Compare` refusé.
- `form-view` : formulaire déduit avec les références non contenantes, après les attributs.
- `actions` : l'objet d'une source simple n'est pas supprimable.
- `config-schemas` : clé `readOnly` d'une source dans le schéma de `app.json` ; comparaison du métamodèle et du schéma pour les références non contenantes.
- `model-editor` : espace de travail et types de base, sources, arbre, formulaire, renommage suivi à l'enregistrement.

## Impact

- **`ortelia-model`** : format des fichiers de modèle (`ReferenceDef::containment`, plus de `refers_to`), compilation (identifiant de la cible), Store (cases de lien et de référence non résolue, suppression d'une cible), Document (lien dans les changements, résolution), constructeur (référence lue comme un texte à résoudre), messages des nouveaux diagnostics.
- **`ortelia-config`** : format 0.14, `readOnly`, vérification des chemins qui citent une référence non contenante.
- **`ortelia-service`** : lecteur et écrivain JSON, résolution après la lecture des sources, sources modifiées par un renommage, source en lecture seule jamais écrite.
- **`ortelia-presentation`** : valeur d'une référence dans les libellés, cellules, champs et conditions ; formulaire déduit ; objets non modifiables d'une source en lecture seule ; actions non applicables ; textes des diagnostics (`locales/*/model.ftl`, `data.ftl`).
- **`ortelia-ui-egui`** : pas de nouveau widget ; captures de l'éditeur mises à jour.
- **Exemples** : `examples/model-editor/` (`metamodel.model.json`, `editor.model.json`, `base-types.json`, `app.json`, nouvelles icônes) ; `examples/annuaire/app.json` passe au format 0.14 sans autre changement.
- **Schémas** : `schemas/model.schema.json`, `schemas/app.schema.json`.
- **Aucune nouvelle dépendance.**
