# Design

## Context

État actuel, après `imports` :
- **`ortelia-model`, module `metamodel::load`** : `Model::load_from(racine, lecteur)` parcourt les imports depuis un fichier racine. Le parcours (`Walk`) se fait en profondeur, imports d'abord, et charge chaque fichier une fois par sa clé (le chemin canonique, ou le nom réservé). Il signale le cycle, l'import introuvable ou illisible, la version et le JSON mal formé, puis compile. Le parcours et la compilation ne sont pas séparés.
- **`ortelia-model`, module `analysis`** : `analyze(store)` convertit les modèles du document (objets de la classe `Model` du métamodèle intégré) en `ModelFile` et les compile avec les modèles intégrés qu'ils importent (`BuiltinImports`). Chaque modèle du document voit tous les modèles du document (D187) ; un import de fichier n'est pas suivi.
- **`ortelia-config`, `SourceDef`** : un seul genre, `File`. `CheckedApp.sources` est une liste de `CheckedSource`, alignée sur `AppContext.sources` (`SourceState`) du service, et c'est par leur indice que la présentation, les actions de source et l'état de session les désignent.
- **`ortelia-service`** : une source lit un fichier par `read_json` (forme de sa cible : un objet ou une liste) et remplace toute sa branche par `Edit::replace`. Il n'existe pas d'opération qui ajoute un fragment à la fin d'une liste.
- **`ortelia-presentation`** :
  - la validation (`ValidationState`) appelle l'analyse à chaque révision ;
  - les candidats d'une liste (`FormRef::link_candidates`) et les lignes choisissables d'une boîte (module `chooser`) parcourent tout le document ;
  - le libellé d'une ligne de l'arbre reçoit déjà le préfixe `* ` d'une source modifiée.

## Goals / Non-Goals

**Goals :**
- Une seule règle de parcours des imports, dans `ortelia-model`, pour l'ouverture d'une application (`load_from`) et pour la source des modèles importés.
- Garder les sources `File` telles qu'elles sont : leurs indices, leurs actions, leur état de session.
- Donner à l'analyse les vrais périmètres sans qu'elle lise de fichier.
- Un recalcul qui ne relit que ce qui entre et garde les objets de ce qui reste, pour que la sélection, les nœuds dépliés et les cibles des références ne bougent pas quand un autre import change.

**Non-Goals :**
- Un genre générique de source à plusieurs fichiers.
- La surveillance des fichiers importés sur le disque.
- Le filtrage par visibilité hors des modèles d'Ortelia : dans une autre application, tout reste visible.

## Decisions

### D189. Parcours des imports séparé de la compilation (`ortelia-model`)

`metamodel::load` expose un parcours qui ne compile pas :

```rust
// ortelia-model, metamodel::load
pub struct ImportGraph {
    /// The files reached, in the order of the walk (imports first), each read once.
    pub files: Vec<GraphFile>,
    /// For each import of the start and of each file, in their order: the index of the file
    /// it designates in `files`, or the error of its loading.
    pub start_imports: Vec<ImportOutcome>,
}
pub struct GraphFile { pub key: String, pub name: String, pub text: String, pub builtin: bool,
                       pub imports: Vec<ImportOutcome> }
pub enum ImportOutcome { File(usize), Failed(ModelLoadErrorKind), Missing /* no `model` */ }

impl ImportGraph {
    /// Walks the imports `imports` of a start file named `start` (its key, `None` without
    /// location), reading each file once by `read`.
    pub fn walk(start: Option<&str>, imports: &[Option<&str>], read: &mut Reader<'_>) -> ImportGraph;
}
```

`Model::load_from` devient : lire la racine, puis `ImportGraph::walk` depuis ses imports, puis compiler (les erreurs rendues restent celles d'aujourd'hui). Les tests de `load.rs` restent valables.

**Le départ du parcours n'est pas un fichier lu**, mais les imports d'un modèle du document. Sa clé, s'il en a une, ferme les cycles (`a` qui importe le modèle édité). Le lecteur reçoit, comme aujourd'hui, le nom de celui qui importe, et pour le départ son emplacement.

**Alternative écartée :** un second parcours dans le service. Il dupliquerait l'identité des fichiers, les cycles et les noms réservés.

### D190. La source `ModelImports` est à part des sources `File` (`ortelia-config`, `ortelia-service`)

`SourceDef` gagne la variante `ModelImports(ModelImportsSourceDef { id, of, target, label })`.

La vérification produit deux listes, toutes deux sans changer les indices des sources `File` :
- `CheckedApp.sources`, les sources `File` seules ;
- `CheckedApp.model_imports`, les `CheckedModelImports { id, of: usize /* indice d'une source File */, target, label }`.

Les règles « un fichier, une branche » portent sur la réunion des deux listes.

Dans le service, `AppContext.model_imports: Vec<ModelImportsState>` contient pour chaque source :
- `entries: Vec<ImportedEntry { key, name, holder: ObjectId }>`, un objet `Model` par fichier, dans l'ordre de la branche ;
- `imports: ImportLinks`, la correspondance (D192) ;
- `signature`, voir D191.

Enregistrer, les actions de source, l'état de session et le drapeau de modification ne parcourent que `sources` : une source des modèles importés n'y entre jamais, ce qui donne par construction la lecture seule, l'absence d'écriture et l'absence d'état de session.

La lecture seule des objets (champs désactivés, ni `Create` ni `Delete`) passe par la même question qu'aujourd'hui, « l'objet est-il dans la branche d'une source en lecture seule ? », étendue aux branches des sources `ModelImports`.

**Alternative écartée :** une énumération de genres dans `SourceState`. Chaque usage de `location`, de `status` et de `saved_at` devrait alors écarter le nouveau genre ; une liste à part les écarte d'office.

### D191. Recalcul par signature des imports (`ortelia-service`)

`AppContext::refresh_model_imports(&mut self) -> bool` :
1. **Signature.** Il calcule, pour chaque source `ModelImports`, la signature de la branche de sa source suivie : la liste des `(ObjectId de l'Import, texte de model)` des imports de ses modèles, plus son emplacement courant.
2. **Rien à faire.** Si la signature est la même que la dernière, il ne fait rien et rend `false`. Le calcul ne parcourt que les imports, une dizaine d'objets au plus.
3. **Sinon :**
   - **Parcours.** Il parcourt les imports par `ImportGraph::walk`. Le lecteur est celui de l'ouverture (`read_model_file`), et le départ est l'emplacement de la source suivie ; sans emplacement, un import relatif est introuvable.
   - **Lecture des fichiers qui entrent.** Il ne lit avec `read_json` que les fichiers dont la clé n'est pas déjà parmi `entries` : un fichier dont la clé est déjà là n'est pas relu par `read_json`. Il passe la forme d'un objet seul de classe `Model`.
   - **Une transaction.** Dans la même transaction, il supprime les objets des entrées qui sortent et ajoute ceux qui entrent à la fin de la liste, par une nouvelle opération `Edit::append(parent, reference, fragment)` (`ortelia-model`), qui enregistre un nouveau changement `Change::Appended { parent, reference, objects }` : `Replaced` dirait que l'ancien contenu est mort, et `Created` qu'un objet vide est créé puis rempli.
   - **Correspondance et journal.** Il recalcule la correspondance, journalise, puis rend `true`.
4. **Fichier qui échoue.** Il n'a pas d'entrée, et son erreur va dans la correspondance.

**Le lecteur lit le texte d'un fichier gardé.** Le parcours a besoin de ses imports, et ces fichiers sont petits. Seul le passage par `read_json` et la greffe sont épargnés.

**Qui l'appelle :**
- l'ouverture (`open_with`), après la lecture des sources `File` ;
- le service lui-même, à la fin de ses opérations de source : `reset_source` (Nouveau), `load_source_from` (Ouvrir, Recharger) et l'écriture sous un autre emplacement (Enregistrer sous). Écart avec le plan, qui confiait ces appels à la présentation : une opération de source qui oublierait le recalcul laisserait des modèles importés périmés ; dans le service, aucun appelant ne peut l'oublier ;
- la présentation (`AppState::dispatch`), après chaque intention, avant la validation : une intention qui n'a pas touché aux imports coûte une signature.

**Ordre des fichiers.** `ImportGraph::walk` rend les fichiers en ordre postfixe (les imports d'un fichier avant lui), l'ordre de la compilation ; la branche des modèles importés le suit à l'ouverture (`commun`, puis `rh` qui l'importe), puis un fichier qui entre plus tard va à la fin.

Une transaction qui ne touche pas d'import coûte une signature, sans lecture.

**Alternative écartée :** examiner le journal de la transaction pour savoir si un import a changé. Ce serait plus précis, mais un changement d'emplacement (Enregistrer sous) n'est pas une transaction, et la signature couvre les deux cas.

### D192. Correspondance des imports passée à l'analyse (`ortelia-model`)

```rust
// ortelia-model, analysis
pub struct ImportLinks {
    /// For each object `Import` reached: the object `Model` of the document it designates, or
    /// the error of its loading.
    pub targets: HashMap<ObjectId, Result<ObjectId, ModelLoadErrorKind>>,
    /// The objects `Model` read from a reserved name, with that name.
    pub builtin: HashMap<ObjectId, BuiltinModel>,
    /// The name of the file of each object `Model` loaded, as its import writes it: the file
    /// that the messages of the compilation cite.
    pub names: HashMap<ObjectId, String>,
}
pub fn analyze_with(store: &Store, links: Option<&ImportLinks>) -> Analysis;
```

**Qui la construit.** Le service la construit (D191). Pour les imports du modèle suivi, il lit les objets `Import` dans le document ; pour ceux d'un fichier chargé, il prend les objets `Import` de son objet `Model`, dans l'ordre, puisque `read_json` garde l'ordre du fichier. La présentation passe celle de la première source `ModelImports` à `ValidationState`. Dans une application sans source `ModelImports`, elle passe `None`, et l'analyse garde le comportement actuel.

**Avec une correspondance, l'analyse :**
- **Périmètre d'un modèle.** Le `FileInfo` d'un modèle du document a pour `scope` lui-même, les modèles que ses imports désignent, et les modèles intégrés importés qui ne sont pas dans le document.
- **Modèle intégré dans le document.** Un modèle de `builtin` est compilé avec `builtin: true` et n'est pas ajouté une seconde fois par `BuiltinImports` (D193).
- **Import en échec.** L'erreur d'un import devient un problème `ProblemKind::Import(ModelLoadErrorKind)`, de sévérité erreur, sur la propriété `model` de l'objet `Import`.

Un `ProblemKind::Import` se range avec les erreurs de compilation pour « la validation l'emporte ». Son message est celui de l'erreur de chargement, sans le fichier qui importe : le problème est déjà sur l'import.

### D193. Un modèle intégré chargé comme donnée remplace le modèle intégré (`ortelia-model`)

La source `ModelImports` lit `ortelia:metamodel` depuis le texte inclus (`BuiltinModel::text`), comme un fichier. Dans l'analyse, l'objet `Model` correspondant est compilé avec `builtin: true`, ce qui permet son package `ortelia`, et `BuiltinImports` ignore un import que la correspondance relie à un modèle du document.

Les classes du modèle partiel viennent alors de l'objet du document. Ce sont donc celles que désignent les références du modèle édité (`Workspace.model` → l'objet `Class` `Model` du document). Le Store des données de l'éditeur reste bâti sur son propre modèle, qui contient le métamodèle intégré compilé depuis le texte : les deux ne se mêlent pas.

### D194. Visibilité d'une cible (`ortelia-model`, `ortelia-presentation`)

`Analysis` garde, pour chaque objet `Model` du document, l'ensemble des objets `Model` qu'il voit, lui compris. `Analysis::visible(store, from, target) -> bool` :
- **Remonter aux modèles.** La fonction remonte les contenants de `from` et de `target` jusqu'au premier objet de la classe `Model` du métamodèle.
- **Le résultat.** Elle rend vrai si l'un des deux n'a pas de modèle, ou si le modèle de `target` est dans l'ensemble de celui de `from`. Sans correspondance, l'ensemble est absent et tout est visible.

La remontée est en O(profondeur), la profondeur d'un modèle étant de 5 au plus.

Dans la présentation :
- **Liste d'une référence.** `FormRef::link_candidates` garde un objet si `visible(objet montré, candidat)`. La cible actuelle n'est pas filtrée, car elle est montrée par `link_choice`.
- **Boîte de choix.** Le calcul des lignes choisissables (`chooser`) ajoute la même condition, avec pour `from` l'objet propriétaire du champ, seulement pour un sélecteur de réponse `Objects` : une réponse `Path` est un chemin de propriétés depuis l'objet, pas une cible, et ses lignes ne sont pas filtrées.

Les deux lisent l'analyse de la dernière révision validée (`ValidationState`). La validation suit chaque révision : elle est donc à jour quand une liste s'ouvre.

### D195. Nom du fichier après le libellé dans l'arbre (`ortelia-presentation`)

`AppContext::imported_entry_name(obj) -> Option<&str>` rend le nom écrit (`ImportedEntry.name`) si `obj` tient une entrée d'une source `ModelImports`.

Le nom écrit est le texte de l'import qui a fait charger le fichier la première fois, par exemple `rh.model.json` ou `ortelia:metamodel` : un import du modèle suivi d'abord, puis ceux des fichiers dans l'ordre du parcours. C'est le nom que l'utilisateur a écrit, et non le chemin joint par le lecteur, qui reste celui du journal. Il nomme aussi le fichier dans les messages de l'analyse (`ImportLinks.names`, « déclaré dans `commun.model.json` »).

Le libellé d'une ligne de l'arbre et d'une ligne de la boîte de choix (`NodeView`) le reçoit après le libellé de l'objet, avec une espace et des parenthèses, communes aux deux langues. C'est le même endroit que le `* ` d'une source modifiée.

### D196. Formats et éditeur

- **`app.json` 0.25** : la variante `ModelImports` ; `cargo xtask gen-schemas`.
- **`editor.model.json`** : la classe `ImportedModels` (liste `models` de `Model`) et `Workspace.imported`. Le format des fichiers de modèle ne change pas.
- **`examples/model-editor/app.json` :**
  - la source `modeles-importes` (`of` : `modele`, cible `/imported/models`, libellé `source.modeles-importes`) ;
  - la présentation de `ImportedModels`, avec le libellé `Modèles importés` et l'icône existante `types-de-base`, faute d'icône propre ;
  - l'enfant `imported` de `Workspace` dans l'arbre, après `baseTypes` ;
  - le jeu `choix-classe`, qui reçoit `Workspace` (enfants `model` puis `imported`) et `ImportedModels` (enfant `models`) ;
  - le sélecteur `classe`, qui part de `/`.

  Les trois niveaux dépliés à l'ouverture déplient aussi `Modèles importés`, comme `Types de base`, et chaque modèle importé, au même niveau que le modèle édité, jusqu'à ses packages, repliés. Un nœud vide à l'ouverture reste replié quand un modèle y entre.
- **`annuaire/app.json`** : seule sa version passe à 0.25.

## Risks / Trade-offs

- **Le métamodèle compilé dans l'analyse.**
  - **Le risque :** l'analyse compile le métamodèle chargé comme donnée à chaque révision, comme elle compilait déjà le modèle intégré depuis son texte. Le coût ne change pas.
  - **La mitigation :** si la mesure de l'éditeur le montre, garder la compilation des modèles importés, inchangés tant que l'ensemble ne change pas. C'est une optimisation à part.
- **Un fichier importé changé sur le disque n'est pas relu** tant que l'ensemble ne change pas. Recharger la source suivie remplace sa branche, ce qui change les `ObjectId` de ses imports, donc la signature : tout est recalculé et relu. C'est le moyen de relire.
- **Une référence vers un modèle importé retiré** devient non résolue. Elle se résout de nouveau quand l'import revient : la cible est retrouvée par son nom, comme pour Recharger.
- **La correspondance reliée par l'ordre des objets `Import`** d'un fichier chargé suppose que `read_json` garde l'ordre d'une liste ; c'est le cas, et un test le vérifie. Un import sans `model` reste à sa place et est noté `Missing`.
- **La visibilité dépend du métamodèle.** Elle ne vaut que pour les objets d'un modèle d'Ortelia, reconnus par la classe `Model` du métamodèle intégré : c'est le même ancrage que l'analyse.
- **Les noms du Store voient tout le document.**
  - **Le risque :** la résolution des références du Store, l'ambiguïté et la forme écrite d'un nom portent sur tout le document, modèles importés de proche en proche compris, alors que la compilation ne laisse voir à un fichier que ses imports directs. Si le modèle édité déclare `rh.Personne` et qu'un import d'un de ses imports déclare `commun.Personne`, sa référence `Personne`, valable pour la compilation, est ambiguë dans le Store (une erreur), et Enregistrer écrirait `rh.Personne`.
  - **La mitigation :** le cas demande deux homonymes, dont un chargé seulement de proche en proche ; un nom qualifié le lève. Le traitement de fond, résoudre les références d'une branche dans le périmètre de son modèle (la correspondance des imports), touche les `Designations` du Store : il est laissé à un changement à part, inscrit dans les pistes de `docs/feuille-de-route.md` (« Noms du Store selon les imports »).
- **Plusieurs modèles suivis.** La correspondance de toutes les sources `ModelImports` est réunie (`AppContext::import_links`) ; elle porte les modèles dont elle suit les imports (`ImportLinks::covered`). Un modèle du document que nulle source ne suit voit tous les modèles du document, comme sans correspondance.
- **Un fichier lu mais refusé comme données** (cas que la garde du métamodèle par le schéma rend théorique) n'a pas d'objet ; son import porte l'erreur `ImportNotModelData` (« le fichier ne se lit pas comme un modèle »), au lieu de rester sans problème.
