# Conception : comparaisons typées

## Context

Motivation et périmètre : voir `proposal.md`. Exigences : `specs/typed-comparisons` et les deltas de `conditions`, `metamodel`, `model-editor` et des autres capacités. Ce changement suit `compilation-tolerante`, dont il utilise le métamodèle intégré (`Model::metamodel_class`) et l'analyse du modèle du document (modèle partiel de la révision, correspondance entre objets `Class` et classes compilées).

État actuel :

- Les conditions sont définies dans `ortelia-model::condition` : `file.rs` (types serde `ConditionDef`, `CompareOp` en `rename_all = "UPPERCASE"`), `check.rs` (le `Checker` suit un chemin, `attribute(path) -> Option<(Vec<RefId>, AttrId)>`, et refuse un opérateur d'ordre sur un type non ordonné par `UnorderedComparison`), et l'évaluation. `ortelia-config` les réexporte pour `app.json`.
- Le formulaire construit ses cellules une fois par classe (`FormView::build_forms`) : une `FieldCell` a un attribut, un type (`AttrType`), un genre de widget (`FieldKind`) et un format (`ValueFormat`, libellés des littéraux). Le champ `value` d'un `Compare` est donc un `TextField` sur un attribut `String`.
- Les conditions d'une contrainte se montrent en lignes d'un champ de contenu (`form::content`), dans un brouillon (`Draft`) dès le premier changement ; chaque ligne a la liste de ses classes, ses champs (formulaire de sa classe, `RowForm`) et ses boutons.
- La boîte de choix (`chooser`) calcule ses lignes choisissables depuis le jeu et la condition du sélecteur.

## Goals / Non-Goals

**Goals:**

- Un seul endroit, `ortelia-model`, qui dit quels opérateurs un type permet et quel type désigne un chemin : la vérification, l'évaluation et l'éditeur s'en servent tous, et ne peuvent pas diverger.
- Les champs typés sans nouveau widget : un champ typé réutilise les genres existants (`NumberField`, `DateField`, `DateTimeField`, `ComboBox`), seule leur source change.
- Aucun coût hors des lignes de conditions du métamodèle intégré.

**Non-Goals:**

- Typer les conditions de `app.json` (incrément 19).
- Filtrer la boîte de choix du chemin d'un `In` ou d'un `Compare` par type.

## Decisions

### D1. Format : `In` et opérateurs de texte

Dans `ortelia-model::condition::file` : `CompareOp` gagne `Contains` et `StartsWith` ; `rename_all = "UPPERCASE"` donnerait `STARTSWITH`, d'où `#[serde(rename = "STARTS_WITH")]` sur cette variante (`CONTAINS` suit la règle). `ConditionDef::In { path: String, values: Vec<InValueDef> }`, `InValueDef { value: String }` (`deny_unknown_fields`, comme `AmongDef`). Une liste d'objets plutôt que de textes, comme `among` : le format reste descriptible par le métamodèle, et une valeur pourra porter plus tard d'autres clés.

`MODEL_FORMAT_VERSION` passe à `0.7`, la version de `app.json` à `0.22`. Le métamodèle (`examples/model-editor/metamodel.model.json`) gagne `In` (après `Compare`, pour la liste des classes d'une ligne), `InValue` (après `Among`) et les deux littéraux ; `facetteMin` et `facetteMax` s'écrivent `Or(Not IsSet min, In baseType.name [Int, Float])`. `cargo xtask gen-schemas` régénère les schémas ; `tests/metamodel_schema.rs` vérifie l'accord des classes et des clés, et la conversion de l'analyse (test d'égalité des `ModelFile` de `compilation-tolerante`) lit `In`.

### D2. Opérateurs permis : une fonction de `ortelia-model`

`CompareOp::allowed_for(attr_type: AttrType) -> bool` et `CompareOp::allowed(attr_type) -> impl Iterator<Item = CompareOp>` (dans l'ordre de l'énumération), où `AttrType` est le type compilé d'un attribut : `String`, `Int`, `Float`, `Boolean`, `Date`, `DateTime`, `Enum(EnumId)` (un type de donnée y est déjà réduit à son type de base). La table de la proposition s'écrit là, une fois. `condition::in_allowed(attr_type)` dit si un `In` est permis (texte, entier, date, énuméré). Réalisation : un `ValueKind` aurait eu exactement les variantes de `AttrType` ; `AttrType` sert directement.

L'erreur `UnorderedComparison` devient `OperatorNotAllowed { path, op }`, qui couvre tout opérateur refusé (ordre sur un texte, `NE` sur un booléen, `CONTAINS` sur un entier) ; nouvelles erreurs `InNotAllowed { path }` (type refusé pour `In`) ; `EmptyList` sert aussi au `In` sans valeur, `InvalidValue` à chaque valeur illisible (située `values[1]`). Messages dans `model.ftl`, français et anglais, et exemples de `message::samples()`.

Alternative écartée : tester les opérateurs dans le `Checker` et, à part, dans la présentation. Deux tables finiraient par diverger ; la présentation n'a pas à connaître la sémantique des opérateurs.

### D3. Chemin résolu depuis une classe

`ortelia-model::condition::resolve_attribute(model, class, path) -> Result<ResolvedAttribute, ConditionErrorKind>`, où `ResolvedAttribute { references: Vec<RefId>, attribute: AttrId, attr_type: AttrType }`. Elle réutilise le `Checker` (méthode `attribute`) avec une liste d'erreurs locale, comme un appel de `check_condition` sur une condition d'un seul chemin : la résolution et la vérification ne peuvent pas diverger (exigence « Attribut et type désignés par un chemin »).

### D4. Classe de contexte par l'analyse

`compilation-tolerante` garde, pour la révision, le modèle partiel, et sa conversion connaît l'objet de chaque déclaration (`Origins`). Ce changement en garde aussi la correspondance d'un objet `Class` à sa classe compilée : `Analysis::class_of_object(obj) -> Option<ClassId>` dans `ortelia-model::analysis` (un `ClassId` est l'indice de déclaration, que `Origins` connaît déjà), lue par la présentation. La classe de contexte d'une condition est celle de l'objet qui contient la contrainte du formulaire : la contrainte est l'objet montré (document), son conteneur est l'objet `Class` (document). Le brouillon ne contient que les conditions ; le renommage d'une classe dans la copie de travail n'y change rien, car la correspondance passe par l'objet, non par le nom.

### D5. Typage d'un champ par objet, à côté de la cellule

Les cellules restent construites par classe. Pour l'objet montré et chaque ligne d'un contenu d'une classe de condition du métamodèle intégré, la présentation calcule, quand elle recalcule les lignes (à la révision, au changement du brouillon ou de la copie de travail), une copie typée de la cellule de chaque champ concerné (`FieldCell` au genre `NumberField`, `DateField`, `DateTimeField` ou `ComboBox`, avec son format), qui porte la conversion (`typing::Typed` : `Data` pour une valeur de données, `Names` pour les littéraux d'un énuméré ou `vrai` / `faux` d'un booléen, `Operators` pour les littéraux de `CompareOp` permis). Ces cellules sont gardées par propriétaire (`FormView.typed`).

`FormRef::field` donne la cellule typée avant celle de la classe, et `FormRef::shown_field(field)` la cellule telle qu'elle est montrée, pour l'interface : valeur montrée (le texte de données lu selon le type de l'attribut désigné, puis rendu dans la langue courante), intentions et candidats de la liste. À l'écriture, la valeur lue est convertie en un seul point (`Typed::stored`) dans la forme des fichiers de données, dans l'attribut `String`. Une saisie illisible est abandonnée, comme celle d'un champ de nombre ou de date (`form-editing`, « Texte illisible »). L'interface dessine le `FieldKind` de `shown_field`, et mesure sa largeur d'après lui.

C'est le « code qui connaît le métamodèle » : le module `form::typing` nomme les classes `Compare`, `CompareAttributes`, `In`, `InValue` et leurs propriétés, retrouvées une fois à l'ouverture par `Model::metamodel_class` (aucune si l'application ne cite pas `ortelia:metamodel`, et le module ne fait rien).

Alternative écartée : *un widget déclaré dans `app.json`* (`"widget": "ConditionValue"`) ou un descripteur de propriété. Il faudrait une version de format, une vérification et un schéma pour un comportement qui ne vaut que pour les classes du métamodèle intégré ; la reconnaissance par l'identité suit la décision prise pour les modèles (`compilation-tolerante`).

### D6. Opérateur remis à l'égalité dans l'intention du chemin

La réponse d'une boîte de choix au champ `path` d'une ligne s'écrit par les intentions du champ (`object-chooser`, « Réponse écrite dans le champ »). Pour une ligne `Compare` ou `CompareAttributes`, la présentation résout le nouveau chemin (D3) et, si l'opérateur actuel n'est pas permis (D2) ou est absent, écrit `EQ`, et vide la valeur d'un `Compare` qui ne se lit pas selon le nouveau type (`false` donné à un énuméré ; `2` reste d'un entier à un décimal), et retire d'un `In` les valeurs qui ne se lisent plus, dans le même changement du brouillon : une seule modification, annulée d'un bloc par Annuler.

Après le test manuel : `EQ` est la valeur par défaut de `op` d'un `Compare` et d'un `CompareAttributes` dans le métamodèle, et une ligne dont le type ne permet que `=` sans valeur parmi (un booléen) ne montre pas sa liste `Opérateur` (champ retiré des champs de la ligne). La liste d'un `Compare` dont le type permet un `In` finit par l'entrée « parmi… » (`operator-among`) : la choisir change la ligne en `In` par `Draft::change_class` (le chemin, de même nom et de même type, est gardé), avec la valeur de la comparaison pour première valeur ; la valeur parmi se trouve ainsi là où l'utilisateur la cherche, parmi les opérateurs.

### D7. Cases des littéraux d'un `In`

Pour une ligne `In` dont le chemin désigne un énuméré, la présentation retire les lignes `InValue` dont la valeur est le nom d'un littéral, et le bouton d'ajout de la liste, et donne à la ligne `In` ses cases (`RowLine::literals : Option<Vec<(String, bool)>>`), placées après ses champs ; les autres valeurs gardent leur ligne `InValue`. Cocher émet `FormIntent::ContentLiteral { field, object, literal, on }` (`FormRef::literal_intent`), une intention de structure comme `ContentMove` : la présentation ajoute un objet `InValue` dans le brouillon (à la position qui garde l'ordre des littéraux, les valeurs qui ne sont pas des littéraux restant après) ou retire celui du littéral. L'interface (`ortelia-ui-egui`, `form::content`) dessine une `Checkbox` par littéral dans le `horizontal_wrapped` de la ligne, nommée par le littéral ; les cases passent à la ligne comme les champs.

### D8. Filtre de la boîte de choix de `other`

À l'ouverture d'une boîte pour le champ `other` d'une ligne `CompareAttributes` (`Intent::OpenChooser`, qui porte le propriétaire et la propriété), `chooser` ajoute aux conditions des lignes choisissables un filtre : la ligne désigne un attribut dont le type (D3, résolu depuis la classe de contexte par le chemin de la ligne) est celui du `path`. Le filtre (`chooser::PathFilter` : le modèle de l'analyse, la classe de contexte et le type attendu) est gardé avec la boîte ouverte, et résout le chemin pointé de chaque ligne ; sans type du `path`, pas de filtre.

### D9. Textes

`ui.ftl` (français, anglais) : `value-true` et `value-false` (« vrai », « faux »), dans `Message` et `Message::samples`. `examples/model-editor/app.json` : libellés `CompareOp.CONTAINS`, `CompareOp.STARTS_WITH`, `In`, `InValue`, `In.path`, `In.values`, `InValue.value`, gabarits `libelle.in` et `libelle.in-value`, présentations de `In` (icône `condition`, `path` non modifiable avec le sélecteur `chemin-attribut`) et de `InValue`.

### Couches

- `ortelia-model` : format (`CompareOp`, `In`, `InValueDef`), opérateurs permis par `AttrType`, vérification et évaluation, `resolve_attribute`, erreurs et messages, version 0.7.
- `ortelia-config` : version 0.22, réexport, schémas.
- `ortelia-presentation` : `form::typing`, cases des littéraux (`form::content`), opérateur remis à l'égalité, filtre de `chooser`, textes.
- `ortelia-ui-egui` : cases des littéraux d'une ligne. Les autres widgets existent.

Aucune bibliothèque nouvelle.

## Risks / Trade-offs

- [Typage sur une révision ancienne] Le modèle de l'analyse est celui de la dernière révision : un attribut ajouté sans appliquer n'est pas encore connu d'une ligne de condition. → Le chemin se choisit dans la boîte, qui montre aussi le document ; le typage suit à Appliquer. Le champ reste alors un texte, jamais faux.
- [Conversion de la valeur] Un texte de données lu puis réécrit change d'écriture (`1.50` → `1.5`). → N'arrive qu'à la modification du champ ; la valeur comparée reste égale.
- [Changement de format] Les fichiers de modèle 0.6 et `app.json` 0.21 sont refusés. → Pas de migration, comme aux versions précédentes ; exemples et fichiers de test mis à jour dans le même changement.
- [`NE` refusé sur un booléen] Une condition écrite à la main qui l'emploie est refusée. → Aucune dans les exemples ; le message dit l'opérateur et l'attribut.

## Migration Plan

Remplacer `0.6` par `0.7` dans les fichiers de modèle (exemples, tests) et `0.21` par `0.22` dans les `app.json` (exemples, tests ; `xtask gen-data` recopie celui de l'annuaire), régénérer les schémas. Pas de retour arrière partiel : le changement se défait d'un bloc.
