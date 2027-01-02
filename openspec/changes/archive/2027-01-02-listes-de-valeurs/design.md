# Conception

## Context

- Le format des modèles a déjà `lowerBound` et `upperBound` pour un attribut, et le mode design montre les deux. Seule la compilation refuse une borne supérieure autre que 1 (`metamodel/compile/layout.rs`).
- Un objet du Store est un bloc de `Slot` de 16 octets. Les listes d'enfants et de liens sont dans des tables à part (`lists`, `link_lists`), et le `Slot` n'en garde que le numéro.
- `Value<'a>` est la valeur d'un attribut, empruntée au Store et copiable ; `OwnedValue` est sa version possédée, pour le journal et les copies de travail. Plusieurs dizaines d'endroits appellent `Store::get`.
- Une référence non contenante multiple se montre déjà partout : colonne, libellé, champ non modifiable, exports. Une liste de valeurs suit le même chemin.

## Goals / Non-Goals

**Goals :** aucun coût pour un attribut à une valeur, en mémoire comme en temps ; une valeur perdue nulle part sans erreur de compilation Rust ou test qui échoue.

**Non-Goals :** modifier un élément d'une liste sans réécrire la liste ; lire une liste plus grande que la mémoire.

## Decisions

1. **Un attribut, non une classe ni un type liste** (`ortelia-model`). C'est le choix d'Ecore (`EAttribute` de `upperBound` -1), et le format l'écrit déjà. Un type `List<String>` ouvrirait les listes de listes, et doublerait la cardinalité.
2. **`Value::List`, et non une seconde fonction de lecture.** `Store::get` rend la liste comme toute valeur, comme `eGet` rend une `EList`. Les copies (brouillon, conversion, journal, écriture) passent alors par le même chemin, et un `match` exhaustif qui oublie la liste ne compile plus. Avec une fonction `values()` à part, un oubli perdrait les valeurs en silence.
   - `Value::List(Values<'a>)` : une vue empruntée, parcourue par un itérateur de `Value`, sans copie. Elle lit soit le Store, soit un `OwnedValue::List(Vec<OwnedValue>)`.
   - Les `if let Value::Str(..)` ne sont pas exhaustifs : une liste y vaut une absence de valeur. La configuration refuse donc une liste là où une seule valeur est lue (§ 7).
3. **Une table de listes dans le Store, de 8 octets par valeur.** `Slot::Values(u32)` est un numéro dans `value_lists: Vec<Box<[u64]>>`. Le type de l'attribut dit comment lire les 8 octets : entier, bits d'un décimal (`f64::to_bits`), `StrRef`, rang d'un littéral, date. Une `Vec<Slot>` répéterait l'étiquette du type à chaque valeur, et doublerait la mémoire d'une longue liste de nombres. `absorb` décale les numéros et les textes, comme pour les autres listes.
4. **Une liste se remplace en entier**, par `Edit::set`, avec un seul `Change::Set`. Un formulaire applique de toute façon tout un champ. Des opérations par élément compliqueraient le journal sans rien apporter avant l'annulation.
5. **Vide vaut absent.** `Edit::set` et le constructeur ramènent une liste vide à `Unset`. Le Store ne rend donc jamais de liste vide (une liste vidée garde seulement son numéro dans la table), `IsSet` et l'écriture n'ont pas de cas particulier, et une référence vide se comporte déjà ainsi.
6. **Lecture en flux** (`ortelia-service`). Le lecteur JSON pousse chaque élément dans le constructeur (`begin_values`, puis les fonctions `set_*` existantes, puis `end_values`) : une seule conversion des types, et des erreurs situées par leur position (`/stations/0/tags/2`). Une valeur fautive est écartée, et le chargement refusé à la fin, comme aujourd'hui. `null` dans une liste est une valeur fautive : l'ôter décalerait les suivantes sans le dire.
7. **Un seul endroit décide si une liste est permise** (`ortelia-config`). Une fonction commune cherche l'attribut d'un chemin et refuse une liste, avec une erreur commune ; les endroits qui montrent une valeur la demandent sans ce refus. Aujourd'hui, une quinzaine d'endroits cherchent un attribut puis comparent son type.
8. **`unique` et la borne supérieure sont des règles de validation**, comme une facette. Refuser un doublon ou une valeur de trop à la lecture empêcherait d'ouvrir le fichier pour le corriger ; l'ôter, comme une `EList` unique, changerait les données en silence. Sur un attribut à une valeur, `unique` est sans effet, et on pourrait y voir une unicité entre objets : le mode design cache son champ, et une contrainte du métamodèle l'avertit.
9. **Textes** (`ortelia-presentation`, `format`). Le séparateur est `, `, celui des références, et `; ` pour des décimaux, dont la virgule française rendrait `1,5, 2,3` illisible. Une cellule et un champ montrent 100 valeurs puis `…` : egui met en page tout le texte d'une cellule, même caché. Le filtre, le tri et l'export lisent toutes les valeurs.
10. **Filtre valeur par valeur.** La liste des valeurs d'une colonne propose chaque élément une fois, et une ligne reste si l'un des siens est coché ; les bornes gardent une ligne dont une valeur est entre elles. Filtrer par la liste entière, comme pour les références, ne trouverait pas toutes les stations `vent`. `Column::written` et `Column::value` deviennent des parcours, d'un seul élément pour une valeur simple.
11. **Tri dans l'ordre des éléments** : le premier, puis le deuxième, avec l'ordre de leur type. Une liste plus courte précède celle qu'elle commence.
12. **Opérateur `CONTAINS` repris**, et non un genre de condition nouveau. Sur un texte, il cherche un morceau ; sur une liste, une valeur égale. Le mode design le propose seul, avec `parmi…`.
13. **`unique` est un attribut d'`Attribute`**, non de `Feature` : une référence ne désigne pas deux fois un objet dans les cas d'usage connus. `ordered` ira de `Reference` à `Feature`, ou sera répété, dans le changement qui s'en sert.
14. **Les trois classes `Import`, `InValue` et `Among` restent.** Elles enveloppent une valeur faute de listes dans le métamodèle. Les remplacer changerait les deux formats sans rien apporter à l'utilisateur ; leurs commentaires diront pourquoi elles restent.

## Risks / Trade-offs

- [`Value` grossit, et `Store::get` est appelé à chaque cellule] → mesurer avant et après par le programme `s1` : au plus 5 % d'écart sur l'accès et la navigation, et même mémoire pour un fichier sans liste. Au-delà, `Values` deviendrait un emprunt de 8 octets.
- [Un endroit qui lit une seule valeur reçoit une liste et montre du vide] → la règle du § 7, et un test qui cite un attribut à plusieurs valeurs à chaque endroit de la configuration.
- [Un attribut obligatoire à plusieurs valeurs ne peut pas être rempli dans un objet créé] → accepté jusqu'au changement suivant : l'objet s'enregistre avec son problème.
- [Une longue liste écrite avec une valeur par ligne allonge le fichier] → même forme que les références multiples ; le contenu est inchangé.
- [Les scénarios de l'analyse citaient une liste comme erreur] → ils prennent une borne supérieure de 0.

### Mesures

Dans WSL2, en alternant la version d'avant et celle d'après, trois fois chacune ; médianes sur le fichier de réseau de 10 Mo, sans liste.

| Mesure | Avant | Après |
|---|---:|---:|
| chargement, en flux | 66,9 ms | 65,4 ms |
| mémoire après chargement | 19,7 Mio | 19,7 Mio |
| allocations pendant le chargement | 133 469 | 133 469 |
| lecture au hasard d'un décimal | 13,6 ns | 12,0 ns |
| parcours de tout l'arbre, par objet | 12,0 ns | 12,0 ns |
| lecture d'un texte sur toutes les listes, par objet | 11,0 ns | 11,0 ns |
| remontée jusqu'à la racine, par niveau | 4,76 ns | 4,76 ns |
| mise en forme de 50 lignes | 23,0 µs | 22,1 µs |
| écriture d'un attribut | 24,3 ns | 24,1 ns |
| création de 1 000 mailles et de leurs coins | 0,48 ms | 0,46 ms |
| insertion puis suppression de 1 000 objets au milieu d'une liste de 100 000 | 16,8 ms | 29,1 ms |

L'accès et la navigation restent dans les 5 % fixés, et la mémoire est la même. Trois précautions y suffisent :

- ce qui ne concerne que les listes est dans une fonction à part, non intégrée à l'appelant, pour que le chemin d'une valeur seule reste court ;
- `OwnedValue::List` est une tranche possédée, et non une `Vec`, qui agrandissait chaque valeur du journal de 24 à 32 octets ;
- un test garde la taille de `Value` et d'`OwnedValue`.

La dernière ligne n'est pas un effet des listes. La recherche d'un objet parmi ses 100 000 frères a les mêmes instructions dans les deux versions ; le compilateur a placé la boucle de la seconde à cheval sur deux lignes de cache. La mesure changera encore d'une compilation à l'autre.

Table de 100 000 personnes, sans liste : tri, ouverture du filtre d'une colonne et exports à 8 % près ; filtre de texte de 2,1 à 2,5 ms ; validation de 6,1 à 7,2 ms ; valeur cochée ou décochée dans le filtre d'une colonne de 4,2 à 6,6 ms. Les limites sont de 200 ms.

## Migration Plan

Les modèles passent au format 0.14, sans migration : ceux du dépôt sont mis à jour. Pour une autre application, changer `formatVersion` suffit. L'état de session et `app.json` ne changent pas.
