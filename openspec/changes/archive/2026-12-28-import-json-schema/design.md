# Conception : créer un modèle depuis un JSON Schema, dans l'arbre

## Context

Voir `proposal.md` pour la motivation. L'import d'un fichier JSON a laissé trois points d'appui :

- `ortelia-service::model_import` rend un `ImportedModel` qui ne dépend pas du format lu : la boîte et la création ne changent pas pour un nouveau format ;
- la boîte « Créer le modèle » et sa transaction (`ortelia-presentation::model_import`) partent de cet `ImportedModel` ;
- `ImportModel` est une action de la fenêtre : `CheckedActionKind::needs_widget` rend `false`, et son application ne regarde pas la sélection.

Neuf schémas ont été examinés, dont les deux du dépôt. Celui des modèles est entièrement exprimable. Celui d'`app.json` l'est aussi, sauf la liste de textes `receive`. Dans les schémas publics, trois choses reviennent : les listes de valeurs simples, les valeurs d'énuméré qui ne sont pas des identifiants (20 des 43 énumérés de CycloneDX 1.6), et les titres.

## Goals / Non-Goals

**Goals:**

- Un fichier conforme au schéma se lit sans erreur, et sans problème de validation inventé par l'import.
- Une seule boîte et une seule transaction pour les deux formats.

**Non-Goals:**

- Un validateur JSON Schema : on tire un modèle d'un schéma, on ne vérifie pas un fichier contre lui.
- Une reprise complète des règles : ce qu'un modèle n'exprime pas est cité, sans mécanisme nouveau pour l'exprimer.

## Decisions

### `ImportModel` agit sur la sélection

`needs_widget` rend `true` pour `ImportModel`. La vérification refuse alors l'action dans la barre de menus, et le menu contextuel la retire quand elle ne s'applique pas, avec le code qui sert à `Create`. Elle s'applique si le seul objet sélectionné est un `Model` auquel on peut ajouter un package : un modèle importé, en lecture seule, ne convient pas. `ActionTarget` (`ortelia-presentation::actions`) reçoit une variante pour elle, et `run_action` émet la demande de fichier, qui garde le modèle visé.

Rien d'autre ne la limite : une application ordinaire qui édite des modèles peut la citer. Le formulaire à appliquer n'est plus une condition, car sélectionner le modèle ouvre déjà la boîte des modifications non appliquées.

L'action n'a pas de clé nouvelle : la classe qu'elle attend est toujours celle du métamodèle.

*Alternative écartée* : garder une action de la fenêtre et la citer dans le menu contextuel. L'entrée serait montrée sur tous les nœuds, puisque la sélection ne compte pas.

*Alternative écartée* : la proposer aussi sur un package, pour créer un sous-package. Les noms à vérifier et la classe racine dépendraient du package choisi, pour un besoin que rien ne montre.

### Le libellé suit le voisin

L'entrée s'appelle « Nouveau package depuis un fichier JSON ou JSON Schema… », sous « Nouveau package » : elle dit ce que le geste ajoute. « Importer » se confondrait avec « Nouvel import », qui cite un autre fichier de modèle.

### Reconnaître un schéma avant de lire

Un schéma tient en mémoire, un fichier de données pas toujours. Un fichier de plus de 16 Mio est donc lu comme des données, en flux, sans rien chercher. Un fichier plus petit est d'abord lu en entier dans un petit arbre JSON ; si sa racine n'est pas celle d'un schéma, l'arbre est jeté et la déduction existante lit le fichier.

L'arbre est un type du module, qui garde l'ordre des clés. `serde_json::Value` ne le garde qu'avec la feature `preserve_order`, que seul `schemars` active aujourd'hui, pour `xtask` : l'ordre des propriétés dépendrait de la façon de compiler.

### Trois étapes pour le schéma

Module `model_import::schema` (`ortelia-service`) :

1. **Résoudre** : suivre les `$ref` internes et ramener chaque nœud à une forme simple (objet, liste, valeur, permis ou non d'être nul), en réunissant les membres d'un `allOf`. Une définition est gardée par son chemin, ce qui arrête les récursions.
2. **Nommer** : une définition donne son nom, un objet sur place celui de sa clé. Les classes, énumérés et types de donnée partagent un seul ensemble de noms, car le métamodèle les veut différents dans un package. La numérotation est celle de `conclude`.
3. **Écrire** le `PackageDef`, avec les bornes, les types de donnée, les titres, et les deux listes de ce qui manque.

La remontée vers la super-classe de ce que toutes les sous-classes ont en commun suit la même règle que `conclude`, avec son propre code : les deux partent de structures différentes.

### Ne jamais être plus strict que le schéma

Une règle approchée signalerait des problèmes sur des fichiers corrects. Chaque règle est donc reprise exactement, ou citée. Trois cas demandent attention :

- `minItems` d'une liste facultative : son absence est permise, donc la borne inférieure reste 0 ;
- `maxItems` de 1 : une borne supérieure de 1 voudrait dire un objet, et non une liste ; la contenance reste illimitée ;
- un motif : il est écrit dans la syntaxe de `regex` 1.12, la bibliothèque qui le lira dans le modèle, avec le sens qu'il a en ECMA-262 (`\d` et `\w` limités à l'ASCII) ; s'il ne peut pas l'être (anticipation, référence arrière), il est cité.

Un schéma permet par défaut des clés qu'il ne décrit pas. Ortelia refuse une clé inconnue, comme pour tout modèle : la garantie porte sur les clés décrites.

### Alternatives sans `_type_`

Le lecteur de données choisit la classe d'un objet par `_type_` seulement. Une alternative sans lui devient donc une classe qui réunit toutes les propriétés, où tout se lit. On y perd l'exclusion entre alternatives, d'où la mention « à vérifier ».

*Alternative écartée* : ne pas reprendre ces propriétés. Un objet écarté fait perdre tout son contenu, et la source ne se lirait plus.

### Texte d'un littéral, comme dans Ecore

`ModelElement` porte le nom des classes, des propriétés et des littéraux, et les libellés désignent leurs éléments par lui. Accepter `en-cours` comme nom de littéral demanderait de l'accepter pour les trois. `EnumLiteral` reçoit donc un attribut facultatif `literal`, le texte écrit dans les fichiers de données, comme `EEnumLiteral.literal`.

- `ortelia-model` : `LiteralDef::literal`, et `EnumType` garde les noms et les textes. La valeur stockée reste la place du littéral : ni le magasin, ni les vues, ni les conditions ne changent.
- `ortelia-service` : le lecteur et l'écrivain JSON passent par les textes. `parse_canonical`, qui sert aussi aux valeurs par défaut et aux conditions, garde les noms.
- Application de design : le formulaire d'un littéral montre les deux champs.

Tout texte est possible, `2.0` ou `application/json` compris, alors qu'un nom ne peut contenir ni `.` ni `/`.

*Alternative écartée* : un type de donnée `String` dont le motif énumère les valeurs. Le champ ne proposerait plus de liste, et les valeurs n'auraient pas de libellé.

### Titres

`ImportedModel` rend les titres avec l'élément qu'ils nomment. `LabelTree::create_under` (`ortelia-presentation::label_sync`) reçoit le texte de chaque élément au lieu de prendre toujours son nom. Un titre va dans toutes les langues : un schéma ne dit pas la sienne.

### Racine abstraite

Un schéma dont la racine est un `oneOf` par `_type_` donne une classe racine abstraite, que la configuration refuse, car elle doit pouvoir créer cet objet. « Créer » ne la désigne donc pas et la boîte le dit : l'utilisateur choisit une sous-classe.

### Bibliothèques

Aucune nouvelle. `serde_json` 1.0.154 lit le schéma, `regex` 1.12 essaie les motifs.

## Risks / Trade-offs

- [Un vrai schéma a beaucoup de listes de textes] → citées dans la boîte ; la lecture d'un fichier qui en contient échoue jusqu'aux attributs multivalués.
- [Le mot `literal` à côté de `literals`] → le terme est celui d'Ecore ; l'application de design l'appelle « Texte dans les fichiers ».
- [L'entrée est moins visible que dans le menu Fichier] → elle est à côté de « Nouveau package », là où commence tout modèle ; le guide le montre.
- [Un motif ECMA-262 n'a pas toujours le même sens pour `regex`] → il est traduit, et le motif du modèle peut donc différer de celui du schéma par son écriture.
- [Deux formats changent] → `app.json` et les fichiers de modèle changent de version dans le même changement, donc une seule conversion pour l'utilisateur.

## Migration Plan

Pas de migration. Les versions passent à 0.45 (`app.json`) et 0.10 (modèles) dans l'application de design, les modèles inclus, `examples/`, `test-data/` et les tests. Une application d'un utilisateur se met à jour en changeant ses deux `formatVersion` ; celle qui cite `ImportModel` dans sa barre de menus doit déplacer l'entrée.
