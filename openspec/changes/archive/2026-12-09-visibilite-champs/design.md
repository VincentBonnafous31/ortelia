# Conception : visibilité des éléments d'un formulaire

## Context

La motivation est dans `proposal.md` (Why). L'état actuel qui guide l'approche :

- **`ortelia-config` (module `form`).** Il lit les éléments d'un formulaire (`FieldDef`, `GroupDef`, `SeparatorDef`, `TextDef`, polymorphes par `_type_`) et les vérifie en `CheckedElement` (champ, groupe à grille propre, séparateur, texte), avec des erreurs situées par la position de l'élément (`form.elements[0].elements[2]`).
- **`ortelia-model` (module `condition`).** Il vérifie les conditions contre une classe (`check_condition`, erreurs `ConditionError` situées) et les évalue (`Evaluator::holds`) sur un objet, avec la copie de travail d'un formulaire (`Edits` : valeurs et liens modifiés). La configuration s'en sert déjà pour les règles et décorations d'icône (`ConfigError::Condition`).
- **`ortelia-presentation` (module `form`).** Il construit une fois par classe une `FormGrid` : une `Grid` (module `grid`, placements calculés en flux par `Grid::new`) et ses cellules (`FormCell`), au même indice. Un champ occupe deux cellules (libellé, widget), et son widget connaît l'indice de son libellé (`label_cell`). La vue (`FormView`) garde l'objet montré et sa copie de travail (`edits`, `link_edits`). `FormView::read` donne à chaque image un `FormRef`, qui calcule à la demande le bandeau et les problèmes.
- **`ortelia-ui-egui` (module `form`).** `draw_grid` parcourt ensemble les cellules et les placements de la grille, mesure la largeur minimale de chaque cellule et demande à la grille la largeur de ses colonnes (`Grid::widths`).

## Goals / Non-Goals

**Goals :**
- Une condition `visible` sur chaque élément, vérifiée à l'ouverture comme une règle d'icône et évaluée par l'évaluateur existant, avec la copie de travail.
- Des indices de cellules stables : la visibilité ne reconstruit pas le formulaire. Les liens libellé ↔ widget, les intentions et les problèmes par champ restent inchangés.
- Toute la logique dans `ortelia-presentation`. L'interface dessine seulement les cellules placées.

**Non-Goals :**
- Pas d'animation ni de place réservée pour un élément masqué.
- Pas de visibilité ailleurs que dans un formulaire : ni colonne, ni arbre, ni menu.
- Pas d'optimisation de l'évaluation au-delà du recalcul à un changement de l'objet, de la copie ou de la révision (D112).

## Decisions

### D110. Condition `visible` des quatre éléments, vérifiée par `ortelia-config`

`FieldDef`, `GroupDef`, `SeparatorDef` et `TextDef` reçoivent `visible: Option<ConditionDef>` (`#[serde(default)]`).
- **Vérification.** La vérification du formulaire appelle `check_condition` de `ortelia-model` contre la classe de la présentation, à l'endroit `<position de l'élément>.visible`. Les erreurs deviennent des `ConfigError::Condition { class, error }`, comme pour une règle d'icône : aucun message nouveau.
- **Résultat.** La condition vérifiée est rangée dans l'élément vérifié (`visible: Option<CheckedCondition>` dans `CheckedField` et dans les variantes `Group`, `Separator` et `Text` de `CheckedElement`).
- **Format.** `APP_FORMAT_VERSION` passe à `0.19` (D117).

Alternative écartée : la seule paire `Field` et `Group`, que citait la feuille de route. La clé coûte la même chose sur les quatre, et masquer un séparateur ou un texte d'aide avec son groupe voisin est un besoin naturel.

### D111. Grille complète gardée, placements des cellules visibles recalculés

La `FormGrid` reste construite une fois par classe, avec toutes ses cellules. Elle garde, au même indice, ce que chaque cellule demande à la grille (`CellSpec`) et sa condition (`Option<Arc<CheckedCondition>>`), et les poids des colonnes ; elle ne garde plus de placements, qui ne valent que pour un objet. Les deux cellules d'un champ partagent la même condition, évaluée une fois.

La vue garde, pour la grille racine et pour chaque groupe, les placements des cellules visibles : un `Vec<Option<Placement>>` au même indice que les cellules, `None` pour une cellule masquée. Ces placements viennent de `Grid::new` appliqué aux seules spécifications (`CellSpec`) des cellules visibles. Les cellules d'un groupe masqué ne sont pas évaluées : elles sont toutes `None`.

Le `FormRef` expose ces placements à côté de la grille (`FormRef::layout`, une `FormLayout`). L'interface ne mesure et ne dessine que les cellules placées.

Alternatives écartées :
- **Reconstruire une `FormGrid` par objet.** Les indices changent (libellés, problèmes, intentions), et chaque sélection coûte des allocations.
- **Évaluer dans l'interface.** C'est interdit : la logique d'affichage reste dans la présentation et doit se tester sans interface.

La grille garde son nombre de colonnes et ses poids : seule la liste des cellules placées change. C'est le placement en flux de `grid-layout`, sans règle nouvelle.

### D112. Recalcul quand l'objet montré, la copie de travail ou la révision a changé

La visibilité est recalculée par `FormView::refresh_if_stale(document)` si la clé du dernier calcul a changé : l'objet montré, la révision du document et un compteur des changements de la copie de travail (`copy_changes`). La comparaison est faite après chaque intention (`AppState::dispatch`) et au début de chaque image (`AppState::prepare`) : une table qui perd des objets supprimés envoie sa sélection à ce moment-là, et un test peut changer le document sans intention. Une intention qui ne touche ni l'objet, ni la copie, ni le document (défilement, filtre, pliage) ne recalcule rien.

Le compteur avance à chaque intention du formulaire qui peut changer la copie (départ d'un champ, case, choix, lien, Appliquer, Annuler, réponse à la boîte des modifications non appliquées), mais pas à la frappe (`Type`) : un texte tapé dans un champ de texte entre aussitôt dans la copie, et un groupe visible tant que ce champ est renseigné disparaîtrait sous le curseur quand on efface son dernier caractère. La frappe compte au départ du champ (`Commit`, émis aussi par Entrée).

Une saisie en cours (texte d'un nombre ou d'une date pas encore lu) ne compte pas : elle n'est pas encore une valeur, comme pour la validation.

`FormView::read` reste sans calcul. Un calcul à chaque image (comme le bandeau) serait plus simple. Mais une condition peut contenir un `Unique`, qui parcourt les voisins, ou un `Cycle` : le payer à chaque image d'un formulaire immobile serait du travail perdu. C'est l'équivalent d'un cache invalidé explicitement, plutôt que d'un getter recalculé (un `@Transient` mis à jour par des écouteurs, en Java).

### D113. Évaluation par l'évaluateur de `ortelia-model`

Un `Evaluator::new(store)` par recalcul évalue les conditions, avec les `Edits` de la vue. Les voisins d'un éventuel `Unique` sont donc comptés une fois pour tout le formulaire. Sans objet montré, une cellule qui a une condition est masquée, et l'évaluateur n'est pas appelé : il n'a pas d'objet.

### D114. Dessin : seules les cellules placées

`draw_grid` (module `form` de `ortelia-ui-egui`) parcourt les cellules avec les placements de la vue et saute une cellule sans placement :
- il ne mesure pas sa largeur minimale ; il passe 0 à `Grid::widths`, puisqu'elle n'occupe aucune colonne ;
- il ne la dessine pas.

Un élément masqué n'a donc pas de nœud d'accessibilité, et les tests vérifient son absence. Aucune API nouvelle d'egui : egui 0.37 et egui_extras restent utilisés comme aujourd'hui, et Context7 n'a rien à confirmer.

### D115. Formulaire du type de donnée de l'éditeur

Dans `examples/model-editor/app.json`, la présentation de `DataType` reçoit un `form` :

```json
"form": [
  { "_type_": "Field", "path": "name" },
  { "_type_": "Field", "path": "baseType" },
  { "_type_": "Group", "label": "groupe.chaine",
    "visible": { "_type_": "Or", "conditions": [
      { "_type_": "Compare", "path": "baseType.name", "op": "EQ", "value": "String" },
      { "_type_": "IsSet", "path": "pattern" },
      { "_type_": "IsSet", "path": "minLength" },
      { "_type_": "IsSet", "path": "maxLength" } ] },
    "elements": [
      { "_type_": "Field", "path": "pattern" },
      { "_type_": "Field", "path": "minLength" },
      { "_type_": "Field", "path": "maxLength" } ] },
  { "_type_": "Group", "label": "groupe.nombre",
    "visible": { "_type_": "Or", "conditions": [
      { "_type_": "Compare", "path": "baseType.name", "op": "EQ", "value": "Int" },
      { "_type_": "Compare", "path": "baseType.name", "op": "EQ", "value": "Float" },
      { "_type_": "IsSet", "path": "min" },
      { "_type_": "IsSet", "path": "max" } ] },
    "elements": [
      { "_type_": "Field", "path": "min" },
      { "_type_": "Field", "path": "max" } ] }
]
```

- **Champs et libellés.** `name` vient de `Type` et garde le libellé `Type.name`. `baseType`, référence non contenante simple, reçoit la liste des cibles par défaut.
- **Titres des groupes.** `groupe.chaine` vaut « Chaîne » en français et « Text » en anglais, `groupe.nombre` « Nombre » et « Number ».
- **Valeurs gardées.** Les `IsSet` gardent un groupe visible tant qu'une de ses facettes a une valeur : la valeur ne disparaît pas de la vue (décision de l'exploration : la visibilité ne touche jamais aux données).
- **Type de base absent ou non résolu.** Le chemin `baseType.name` n'a pas de valeur, et la comparaison est fausse (voir `conditions`). Seuls les groupes qui ont une valeur restent montrés, et la validation signale le type de base obligatoire.

Le formulaire déclaré remplace le formulaire déduit pour `DataType` seulement (sections héritées de la classe la plus proche, voir `class-presentations`). `Enum` et `BaseType`, autres sous-classes de `Type`, gardent le formulaire déduit.

### D116. Contraintes des facettes dans le métamodèle

`DataType` reçoit, dans `metamodel.model.json`, cinq contraintes `WARNING`, chacune portée par sa facette (`feature`). Elles sont de même forme : la facette est vide, ou le type de base l'admet. Par exemple, pour le motif :

```json
{ "name": "facetteMotif", "severity": "WARNING", "message": "contrainte.facette-motif",
  "feature": "pattern",
  "condition": { "_type_": "Or", "conditions": [
    { "_type_": "Not", "condition": { "_type_": "IsSet", "path": "pattern" } },
    { "_type_": "Compare", "path": "baseType.name", "op": "EQ", "value": "String" } ] } }
```

- **Les cinq contraintes.** `facetteLongueurMin` et `facetteLongueurMax` ont la même forme que `facetteMotif`. `facetteMin` et `facetteMax` admettent `Int` ou `Float` (un `Or` de deux `Compare`).
- **Messages.** Ils sont dans `examples/model-editor/app.json`, en français et en anglais. Par exemple : « Un motif ne s'applique qu'au type de base String. » / « A pattern applies to the String base type only. »
- **Type de base vide.** Une facette renseignée avec un type de base vide reçoit l'avertissement en plus de l'erreur de valeur obligatoire. C'est cohérent, et cela n'appelle pas de cas particulier.
- **Ce qu'elles ne font pas.** La compilation du modèle ne change pas : un fichier qui a une facette sans objet se compile toujours. Les contraintes servent à l'éditeur, comme `identifiantObligatoire`.
- **Garde par le schéma.** Le test `metamodel_schema.rs` ne regarde pas les contraintes. La spécification `metamodel` demande que les exemples les respectent, ce que vérifie le test existant des exemples sans problème.

### D117. `app.json` au format 0.19

La clé `visible` change la forme de `app.json` : son format passe à 0.19, sans migration, comme à chaque version.
- **Fichiers mis à jour.** `examples/annuaire/app.json`, `examples/model-editor/app.json` et les fichiers des tests qui déclarent `"formatVersion": "0.18"`. `cargo xtask gen-data` recopie `app.json` de l'annuaire et suit sans changement.
- **Schéma.** `schemas/app.schema.json` est régénéré par `cargo xtask gen-schemas`.

## Risks / Trade-offs

- [Le formulaire saute quand la visibilité change : les éléments suivants montent ou descendent] → C'est voulu (« sans place »). Le changement suit une action de l'utilisateur dans le même formulaire, et il voit tout de suite ce qui apparaît.
- [Un champ masqué peut porter un problème que l'on ne voit pas sur le champ] → Le bandeau et l'arbre le comptent toujours. Dans l'éditeur, les `IsSet` gardent visible un groupe qui a une valeur. Une application qui masque un champ obligatoire en assume le choix.
- [Recalcul oublié à un point de changement : visibilité périmée] → Les tests de `ortelia-presentation` couvrent chaque point : sélection, saisie, choix d'un lien, Appliquer, Annuler, transaction extérieure.
- [Coût d'une condition lourde (`Unique` sur une grande liste)] → Elle n'est évaluée qu'aux changements (D112), avec un seul évaluateur par recalcul (D113).

## Migration Plan

Sans migration automatique : `app.json` 0.18 est refusé, et l'erreur cite les deux versions. Pour adapter un fichier, il suffit de changer `formatVersion`, puisque `visible` est facultative.
