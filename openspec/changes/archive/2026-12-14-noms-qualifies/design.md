# Conception : noms qualifiés

## Context

Voir `proposal.md` pour la motivation. État actuel :

- **Compilation** (`ortelia-model`, `metamodel/compile.rs`) : deux tables de noms, à plat. La première, `class_by_name`, sert aux super-classes et aux types des références. La seconde, `types`, sert aux types des attributs et au type de base d'un type de donnée ; les types de base y sont d'abord insérés, puis les énumérés et les types de donnée. Un nom déjà présent dans sa table est une erreur, `DuplicateClass` ou `DuplicateType`, signalée sur la seconde déclaration. Les déclarations connaissent leur chemin de packages (`Declarations::class_paths`…).
- **Modèle compilé** : `Model::class_id(name)` et `Model::enum_id(name)` cherchent un nom simple. Ils sont appelés par la configuration (`ortelia-config` : `check.rs`, `form.rs`, `chooser.rs`, `labels.rs`), par la présentation (`labels.rs`) et par la lecture JSON (`ortelia-service`, `json.rs`, pour `_type_`).
- **Store** (`store/links.rs`) : `for_each_designation` parcourt les objets vivants des classes désignables (cibles d'une référence non contenante et leurs sous-classes) et les range par `(classe cible, identifiant)`. Le même parcours sert à la résolution (`resolve_links`), aux doublons (`duplicate_identifiers`) et à `Designations`, utilisé par la présentation. L'écriture d'un lien et le texte montré d'une référence (`shown::link_text`) donnent `identifier_of(cible)`.
- **Source modifiée** (`ortelia-service`, `AppContext::is_source_modified_since`) : déduite du journal du Document. Un changement d'identifiant rend modifiées les sources qui ont une référence résolue vers l'objet renommé.
- **Éditeur de modèles** : `Package`, `Class`, `Enum`, `DataType` et `Feature` ont un attribut identifiant `name`, mais `Model` n'en a pas. Le nom complet d'une classe dans le document est donc celui que lui donne la compilation : ses packages, puis son nom.

## Goals / Non-Goals

**Goals :**
- une seule implémentation de la règle (nom complet, résolution, ambiguïté, forme écrite), dans `ortelia-model`, utilisée par la compilation, le Store, la configuration et la lecture et l'écriture des données ;
- aucun coût nouveau pour les objets non désignables (les personnes de l'annuaire), et un coût proportionnel à la profondeur pour les autres ;
- des fichiers existants lus, compilés et réécrits à l'identique.

**Non-Goals :**
- le périmètre des noms par les imports (changement `imports`) ;
- un réglage d'unicité globale d'un identifiant ;
- des noms qualifiés dans les chemins des conditions et dans les chemins des sélecteurs (`chooser`), qui désignent des propriétés pas à pas depuis un objet.

## Decisions

### D1. Un module `naming` dans `ortelia-model`

Le module donne trois choses :
- `NameIndex<T>` : un index construit à partir de paires (segments du nom complet, valeur) ;
- `resolve(name) -> Resolved<T>` : `One(T)`, `Ambiguous(Vec<T>)` ou `None` ;
- `written(segments, value) -> String` : la forme écrite.

L'index range chaque valeur sous chacun des suffixes de son nom complet, pris à une frontière de `.`. Une entrée garde deux listes de candidats :
- `exact` : les valeurs dont c'est le nom complet ;
- `suffix` : celles dont c'est un suffixe strict.

`resolve` regarde `exact`, puis `suffix`. Un candidat unique donne `One`, plusieurs donnent `Ambiguous`.

`written` essaie les suffixes du plus court au plus long, et rend le premier que `resolve` ramène à la valeur. Le nom complet entier y parvient toujours, sauf pour un doublon, qui garde alors son nom complet.

Une clé de l'index est un texte. Pour un nom d'un seul segment, le texte est emprunté à l'identifiant, sans copie (`Cow<str>`, comme un `std::string_view` qui ne devient une `std::string` que si besoin). C'est le cas de tous les objets sans contenant identifié, donc de toutes les personnes de l'annuaire : l'index coûte alors ce que coûte l'index actuel.

Alternative écartée : une recherche linéaire parmi les noms complets à chaque résolution. Elle serait quadratique à l'ouverture d'un document qui a beaucoup de références.

### D2. Compilation : deux index de noms complets (`ortelia-model`)

La passe 1 de `compile` construit deux index :
- un pour les classes ;
- un pour les types : les types de base, sous leur nom seul, puis les énumérés et les types de donnée.

Les segments sont les noms des packages de la déclaration, puis son nom. Un même nom complet déclaré deux fois reste `DuplicateClass` ou `DuplicateType`, signalé sur la seconde déclaration, la première gardant le nom. Une résolution `Ambiguous` est une erreur nouvelle, `ModelError::AmbiguousName { name, candidates }`, située comme l'erreur d'un nom inconnu : sur la clé `superClass`, `type` ou `baseType`. Les candidats sont les noms complets, triés.

Le `Model` compilé garde le nom complet de chaque classe et de chaque énuméré, et les deux index. Il offre :
- `Model::find_class(name) -> Result<ClassId, NameError>` et `Model::find_enum(name)`, où `NameError` est `Unknown` ou `Ambiguous(candidates)` ;
- `Model::class_id(name)`, gardé pour les appels internes, réduit à `find_class(name).ok()` ;
- `Model::class_name(class)`, la forme écrite parmi les classes, pour `_type_` ;
- `Model::full_name(class)`.

### D3. Store : noms complets des objets désignables (`ortelia-model`)

Le nom complet d'un objet du Store se calcule en remontant ses contenants (`Store::container`). On garde l'identifiant de chacun dont la classe a un attribut identifiant et dont la valeur n'est pas vide. La profondeur est faible : au plus quatre ou cinq dans un modèle.

`for_each_designation` passe désormais les segments du nom complet. Ce qu'il alimente :
- l'index de `resolve_links`, une clé par `(classe cible, suffixe)` ;
- `duplicate_identifiers`, qui compare les noms complets ;
- `Designations`, qui rend `Resolved` (avec les candidats pour un nom ambigu) et donne la forme écrite d'un objet pour une classe cible.

La règle est celle de D1, et les noms complets du Store sont ceux de la compilation pour un modèle lu comme des données. Un test le vérifie sur les trois modèles des exemples : pour chaque objet `Class`, son nom complet dans le Store est celui que le modèle compilé donne à sa classe.

### D4. Écriture et texte montré d'une référence (`ortelia-model`, `ortelia-service`, `ortelia-presentation`)

L'écriture d'une source construit une fois les `Designations` du Store. Chaque lien est écrit par la forme écrite de sa cible pour la classe cible de sa référence. Il y a un chemin rapide : quand l'identifiant seul désigne déjà la cible (une recherche dans l'index), il est écrit tel quel.

Les `Designations` sont gardées par le Store lui-même (`Store::designations`, un `OnceLock`) : construites au premier appel après un changement des objets, de leurs identifiants ou de leurs contenants, puis gardées jusqu'au suivant, donc une fois par révision montrée ; vides sans référence non contenante dans le modèle. Chaque écriture du Store qui peut changer un nom (création, valeur, suppression, déplacement, greffe d'une branche) les oublie ; un changement de lien, non. `shown::link_text` les consulte : libellés, gabarits, colonnes et champs de texte montrent la forme écrite. La réalisation a préféré ce cache du Store à une table gardée par la présentation : le texte d'une référence se calcule en une trentaine d'endroits qui ne reçoivent que le Store (libellés des objets dans l'arbre, la table, les listes, les boîtes, les problèmes), et la table du formulaire pour les cibles d'un brouillon, gardée par révision, devient inutile.

### D5. Source modifiée par un changement de forme écrite (`ortelia-service`)

Une transaction qui touche les noms peut changer la forme écrite de références situées dans d'autres sources, sans changer ces références. Une transaction touche les noms quand elle :
- change l'identifiant d'un objet ;
- crée, supprime ou déplace un objet d'une classe désignable, ou un objet qui en contient.

Pour chaque source chargée, le service garde la forme écrite de ses liens, calculée à la lecture et à l'écriture (un `Vec<String>`, dans l'ordre du parcours de la branche). Après une transaction qui touche les noms, il la recalcule pour les sources non modifiées. Une source dont une forme écrite a changé devient modifiée. Le coût est proportionnel au nombre de liens, et seulement pour de telles transactions : aucun dans l'annuaire, qui n'a pas de référence non contenante.

Alternative écartée : rendre modifiées toutes les sources qui ont des liens dès qu'un nom change. C'est plus simple, mais un renommage dans l'éditeur ferait réécrire les types de base, en lecture seule, ou des fichiers que rien ne change.

### D6. Données : `_type_` (`ortelia-service`)

La lecture JSON résout `_type_` par `Model::find_class`. Une classe ambiguë est une erreur de lecture nouvelle, `DataError::AmbiguousClass { name, candidates }`. L'écriture donne `Model::class_name(class)`.

### D7. Configuration : noms de classe et clés de libellé (`ortelia-config`, `ortelia-presentation`)

Les recherches de noms de classe de la vérification passent par `Model::find_class`. `ConfigError::AmbiguousClass { name, candidates }` s'ajoute à l'erreur d'une classe inconnue, au même endroit. Ces noms sont ceux de la racine, des présentations, des formulaires, des actions, des sélecteurs et des conditions `InstanceOf`.

Une clé de libellé se lit ainsi :
1. la clé entière, résolue comme un nom de classe ou d'énuméré, désigne cet élément ;
2. sinon, si elle a un `.`, le dernier segment est le nom d'une propriété ou d'un littéral, et le reste un nom de classe ou d'énuméré résolu par la règle.

Les clés actuelles (`Personne`, `Personne.nom`, `SituationFamiliale.MARIE`) se lisent comme avant. Une étape ambiguë donne l'avertissement `ConfigWarning::AmbiguousLabelKey { key, lang, candidates }`, et la clé ne libelle rien. La clé qu'Ortelia cherche pour un élément est sa forme écrite : `rh.Personne.nom` quand il y a deux `Personne`. La présentation cherche le libellé sous chaque nom qui désigne la classe ou l'énuméré, du plus court au nom complet (`Model::designating_class_names`, `designating_enum_names`, calculés une fois à la compilation) : une clé plus qualifiée que nécessaire (`annuaire.Personne.nom` sans homonyme) libelle aussi l'élément, comme la configuration l'accepte. Un libellé manquant se montre `#` + forme écrite + `#`.

### D8. Problème d'une référence ambiguë (`ortelia-model`)

`ProblemKind::UnresolvedReference` est gardé pour un nom introuvable. `ProblemKind::AmbiguousReference { candidates }` est nouveau : les noms complets, triés, dix au plus. Il a son propre message dans `model.ftl`, en français et en anglais, avec un exemple dans `message::samples()`. Les problèmes de la révision le donnent après la résolution qui suit chaque transaction, comme une référence non résolue.

### D9. Messages

Nouvelles erreurs et avertissements :
- `ModelError::AmbiguousName` (`model.ftl`) ;
- `DataError::AmbiguousClass` (`data.ftl`) ;
- `ConfigError::AmbiguousClass` et `ConfigWarning::AmbiguousLabelKey` (`config.ftl`) ;
- `ProblemKind::AmbiguousReference` (`model.ftl`).

Chacun a ses exemples dans les `samples()` de sa crate et ses messages dans les deux langues. Les candidats sont joints par `` `a`, `b` ``, le séparateur déjà commun aux listes de noms techniques. Le `Display` anglais cite le nom et les candidats : ce sont des noms du modèle, non des valeurs des données.

## Risks / Trade-offs

- **[Un ajout rend ambigu un nom déjà écrit dans un fichier non rechargé]** : la référence ne se résout plus à la lecture suivante et elle est signalée, sans jamais être liée au hasard. D5 rend modifiée la source concernée, si bien qu'Enregistrer l'écrit qualifiée.
- **[Coût de l'index]** : un suffixe par segment et par objet désignable, et rien pour les objets non désignables. `table-bench` garde ses seuils ; les mesures de la validation et de l'écriture de 100 000 personnes restent comparables à celles d'avant.
- **[Coût de D5]** : il faut recalculer les formes écrites des liens après chaque transaction qui touche les noms. Dans l'éditeur, cela fait quelques centaines de liens, au plus quelques milliers pour un grand modèle. Si c'est mesuré trop cher, ne recalculer que les liens dont la cible a pour nom simple un nom touché par la transaction.
- **[Clés de libellé à double lecture]** : une clé `a.b` pourrait désigner la classe `b` du package `a`, ou l'attribut `b` de la classe `a`. La lecture préfère la classe (D7). Le conflit suppose un package nommé comme une classe qui a un attribut nommé comme une classe de ce package : il est improbable, et la forme écrite qu'Ortelia cherche pour l'attribut l'évite (elle est qualifiée dès que la lecture serait ambiguë).
- **[Identifiant qui contient un point]** : le nom complet joint les segments par `.`, et le nom complet exact passe avant un suffixe : une personne `J.Dupont` se confondrait avec une personne `Dupont` d'un contenant `J`. Un identifiant qu'une référence peut désigner ne doit donc pas contenir `.` : la validation le signale (`ProblemKind::IdentifierSeparator`, sur l'attribut identifiant, pour le document comme pour la copie de travail). Un objet qu'aucune référence ne désigne reste libre. Une comparaison par segments a été écartée : elle compliquait la règle pour un cas que la validation suffit à signaler.
- **[Cible d'un brouillon perdue]** : un brouillon garde ses cibles par leur nom complet. Si un contenant de la cible est renommé ailleurs avant Appliquer, ce nom ne désigne plus rien. Le brouillon retient les noms de ses cibles qui désignaient un objet du document à sa dernière vérification (`Draft::lost_targets`, appelée à chaque nouvelle révision, comme la vérification de D131) ; si l'un ne désigne plus rien, le brouillon est abandonné, avec la boîte de D131. Garder la cible par objet (piste de la feuille de route de l'éditeur) reste possible plus tard.
- **[Deux règles qui divergeraient]** : le test de D3 compare les noms complets du Store à ceux de la compilation, sur les modèles des exemples.

## Mesures

`table-bench` sur 100 000 personnes, en release dans WSL2, comparé au commit de départ (même fichier généré) :

| Étape | Avant | Après |
|---|---:|---:|
| validation du document | 7,5 ms | 7,4 ms |
| écriture de la première source | 43 ms | 42 ms |
| reconstruction des problèmes (validation et table comprises) | 65 ms | 62 ms |

Les seuils tiennent. Une première version cherchait les noms qui désignent une classe à chaque recherche de libellé, une fois par problème : la reconstruction passait à 80 ms ; ces noms sont depuis calculés une fois à la compilation.
