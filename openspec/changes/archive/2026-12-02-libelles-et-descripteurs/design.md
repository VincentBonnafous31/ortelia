# Design

## Context

Voir `proposal.md` (Pourquoi) pour la motivation. État du code qui oriente la conception :

- `ortelia-config` vérifie les présentations en `CheckedPresentation { label: Option<AttrId>, tree, table, form }` (module `check`). `CheckedApp::presentation_of(model, class)` renvoie la présentation entière de la classe ou de sa plus proche classe mère qui en a une ; `tree_children` en dépend. `ortelia-presentation` l'enveloppe dans `nearest_presentation` (`lib.rs`), appelée par la table (`table.rs`), le formulaire (`form.rs`) et les libellés d'objets (`object_label.rs`).
- `ValueFormat` (`ortelia-presentation`, module `format`) met en forme une valeur (`cell`, `text`) et lit un texte saisi (`read`). Le texte de filtre d'une ligne de table est fait des `cell` de ses colonnes ; le tri compare les valeurs stockées.
- `ObjectLabels` (`object_label.rs`) prépare une règle par classe (`LabelRule::Attribute` ou `Class`) à la création du widget et à chaque changement de langue. Les clés manquantes sont relevées par `LabelLookup` au moment où elles sont cherchées.
- Le formulaire désactive tous ses widgets sans objet (`FormRef::editable`, `Ui::add_enabled_ui` d'egui 0.37 dans `ortelia-ui-egui` : la section est grisée et n'émet aucune interaction, API vérifiée dans Context7). Aucune nouvelle dépendance.
- La conversion d'un texte canonique en valeur (`"-1"`, `"1985-03-12"`, date-heure avec décalage) n'existe que dans `Builder::set_text` (`ortelia-model`, module `builder`).
- Les clés de libellés citées (formulaires, titre, actions) sont relevées par `ortelia-config` (module `labels`) pour l'avertissement `UnknownLabelKey`.

## Goals / Non-Goals

**Goals:**
- Une seule règle de recherche des sections, dans `ortelia-config`, que la présentation n'a plus à reproduire.
- Gabarits analysés et vérifiés une fois, à l'ouverture, dans chaque langue ; en mode run, un libellé n'est qu'une concaténation de valeurs mises en forme.
- Les textes des valeurs décrites passent par `ValueFormat` : table, filtre, formulaire, saisie et libellés en profitent sans code propre à chacun.

**Non-Goals:**
- Pas de précalcul d'une présentation « résolue » par classe : la recherche n'a lieu qu'à la création des widgets et au changement de langue, jamais à chaque image.
- Pas de cache des libellés d'objets : la règle de la classe suffit, comme aujourd'hui.

## Decisions

### D1. Recherche section par section dans `ortelia-config`

`CheckedApp` (`ortelia-config`, module `check`) remplace `presentation_of` par une méthode par section : `label_of(model, class) -> Option<&CheckedLabel>`, `table_of`, `form_of`, `tree_children` (même signature, nouvelle règle) et `feature_of(model, class, attr) -> Option<&CheckedFeature>`. Les quatre premières passent par une fonction privée :

```rust
fn nearest_section<'a, T>(
    &'a self,
    model: &Model,
    class: ClassId,
    section: impl Fn(&'a CheckedPresentation) -> Option<&'a T>,
) -> Option<&'a T>
```

qui parcourt la classe puis ses ancêtres et rend la première section présente. Le paramètre `section` est une fermeture, l'équivalent d'une `Function<CheckedPresentation, Optional<T>>` en Java : `nearest_section(model, class, |p| p.table.as_ref())`. La durée de vie `'a` dit au compilateur que la section rendue est empruntée à `self`, comme une référence C++ qui ne doit pas survivre à l'objet. `feature_of` fait le même parcours, mais cherche dans chaque présentation l'entrée de l'attribut (entrée prise en entier, voir `class-presentations`).

`nearest_presentation` disparaît de `ortelia-presentation` : la table, le formulaire, l'arbre et les libellés appellent la méthode de leur section.

*Écarté* : fusionner à l'ouverture, pour chaque classe, les sections héritées dans une présentation résolue. Plus rapide à l'usage, mais l'usage est rare (création des widgets), et il faudrait aussi fusionner les descripteurs attribut par attribut.

### D2. Libellé : deux clés facultatives plutôt qu'un enum serde

`LabelDef` (`ortelia-config`, module `app`) devient `{ path: Option<String>, text: Option<String> }`, et la vérification exige exactement l'une des deux (erreur qui cite `path` et `text`). Le résultat vérifié est un enum :

```rust
pub enum CheckedLabel {
    Attribute(AttrId),
    Template(CheckedTemplate),
}
```

un type somme, comme une classe scellée à deux sous-classes en Java ou un `std::variant` en C++, que le `match` oblige à traiter en entier.

*Écarté* : un enum serde `#[serde(untagged)]` lu directement. Son erreur (« data did not match any variant ») ne dit ni la classe ni la clé, ne se traduit pas, et la forme du fichier ne serait plus descriptible par le métamodèle, qui ne connaît le polymorphisme que par `_type_`.

### D3. Gabarits analysés et vérifiés à l'ouverture, dans chaque langue

Un nouveau module `template` de `ortelia-config` analyse un texte en morceaux : `parse(text) -> Result<Vec<Piece>, TemplateError>`, avec `Piece::Text(String)` (accolades doublées déjà réduites) et `Piece::Attribute(String)`. La vérification de la présentation analyse la clé dans chaque langue de `labels` où elle a un texte, résout chaque attribut (hérité compris, non booléen) et produit :

```rust
pub struct CheckedTemplate {
    pub key: String,
    /// One entry per language of `languages`, in their order; `None`: no text in it.
    pub by_language: Vec<Option<Vec<CheckedPiece>>>,
}
pub enum CheckedPiece { Text(String), Attribute(AttrId) }
```

Les erreurs sont de nouvelles variantes de `ConfigError` (attribut inconnu, attribut booléen, accolade seule ou nom vide), chacune avec la classe, la clé, la langue et le texte fautif, son bras dans `user_message()`, son exemple dans `message::samples()` et son message dans `locales/fr/config.ftl` et `en/config.ftl` (`ortelia-presentation`).

*Écarté* : analyser le gabarit dans `ortelia-presentation`, à chaque changement de langue. Une faute dans le texte anglais ne serait vue qu'au passage à l'anglais, en cours de session, alors qu'une erreur de configuration doit arrêter l'ouverture.

### D4. Libellé d'un objet par gabarit (`ortelia-presentation`)

`LabelRule` gagne une variante `Template { pieces: Vec<RulePiece>, class_label: String, any_attribute: bool }`, où `RulePiece` est un texte ou un attribut avec son `ValueFormat` (comme `LabelRule::Attribute`). `ObjectLabels::relabel` choisit les morceaux de la langue courante (`by_language`) ; sans texte dans cette langue, la règle donne `#clé#` pour tout objet et `LabelLookup` relève la clé manquante. Le rendu concatène les textes et les `cell` des attributs (vide sans valeur), puis enlève les espaces de début et de fin ; si le gabarit cite au moins un attribut et qu'aucun n'a de valeur, il rend `class_label`. Les littéraux des attributs énumérés cités et les textes de leurs valeurs décrites sont cherchés en préparant leur `ValueFormat` : leurs absences sont relevées par le même mécanisme.

### D5. Valeur canonique lue par `ortelia-model`

La conversion de `Builder::set_text` devient une fonction publique du module `value` de `ortelia-model` : `parse_canonical<'a>(model: &Model, attr_type: AttrType, text: &'a str) -> Option<Value<'a>>`. Le constructeur l'appelle (même comportement) ; `ortelia-config` l'appelle pour les `value` des descripteurs et garde le résultat en `OwnedValue` (`ortelia-model`, module `document`). Une seule définition de la forme canonique : celle des fichiers de données.

### D6. Descripteurs vérifiés (`ortelia-config`)

`PresentationDef` gagne `features: Vec<FeatureDef>`, avec `FeatureDef { path, editable: Option<bool>, values: Vec<ValueTextDef { value, label }> }`, vérifiés en :

```rust
pub struct CheckedFeature {
    pub attr: AttrId,
    pub editable: bool,
    pub values: Vec<(OwnedValue, String)>, // canonical value, key of its text
}
```

dans `CheckedPresentation::features` (quelques entrées : recherche linéaire). Les règles sont celles de `app-config` (attribut connu et décrit une fois, `values` d'un entier, d'un décimal, d'une date ou d'une date-heure, valeur lisible et non répétée, textes distincts dans chaque langue). La comparaison des textes ignore les espaces de bord et la casse par `str::trim` et `str::to_lowercase` ; la lecture d'un texte saisi (D7) fait la même chose. La règle « le texte ne doit pas se lire comme une valeur » est écartée : la lecture des nombres et des dates dépend des conventions de la langue, qui sont dans `ortelia-presentation`, et le texte d'une valeur est de toute façon lu en premier (voir `class-presentations`).

### D7. Textes des valeurs dans `ValueFormat` (`ortelia-presentation`)

`ValueFormat` gagne `texts: Vec<(OwnedValue, String)>` : les valeurs décrites et leurs textes dans la langue courante, remplis là où le format est construit (colonne de table, champ de formulaire, attribut d'un libellé) à partir de `feature_of`. `cell` et `text` cherchent d'abord la valeur dans `texts` (comparaison par `OwnedValue::as_value`), `read` cherche d'abord le texte saisi. Le filtre de la table, fait des `cell`, trouve donc `aucun` sans changement ; le tri compare toujours les valeurs stockées. Le changement de langue reconstruit déjà ces formats (`relabel`) : les textes suivent.

`ValueFormat` perd la dérivation `Eq` et garde `PartialEq` : `OwnedValue` contient des `f64`, qui ne sont pas `Eq` en Rust (NaN n'est pas égal à lui-même ; Java a le même piège avec `Double.equals` et `==`).

### D8. Champ non modifiable

`FieldCell` (`ortelia-presentation`, module `form`) gagne `editable: bool`, pris de `feature_of` à la construction du formulaire, déclaré ou déduit. `FormRef::field_editable(&FieldCell)` vaut `editable() && field.editable` ; `ortelia-ui-egui` (module `form`) le passe à `add_enabled_ui` au lieu de `editable()`. `FormState::apply` ignore aussi `Type`, `Commit`, `Set` et `OpenCalendar` pour un attribut non modifiable : un widget désactivé n'émet rien, mais la présentation ne se fie pas à l'interface (scénario « Intention ignorée »).

### D9. Clés citées et libellés manquants

Le module `labels` de `ortelia-config` ajoute aux clés citées les clés des gabarits et les clés des textes des valeurs décrites : elles ne produisent plus `UnknownLabelKey`. Les libellés manquants viennent des recherches faites par les widgets affichés (D4, D7) : aucune liste à tenir à part.

### D10. Application de l'éditeur

`examples/model-editor/app.json` (format 0.12) : modèle `metamodel.model.json`, racine `Model`, source `modele` de fichier `../annuaire/annuaire.model.json` et de cible `/` (le chemin est joint au dossier de `app.json` par `ortelia-service`, sans contrainte de dossier) ; canal `selection` ; split horizontal entre l'arbre `arbre` (deux niveaux dépliés) et le formulaire `proprietes` sans classe. Présentations : un gabarit par classe nommée (`Package`, `Class`, `Enum`, `DataType`, `Attribute`, `Reference`, `Constraint`), `name` pour `EnumLiteral` ; `Model` garde le libellé de sa classe (`Modèle`). La présentation de `Model` décrit `formatVersion` non modifiable ; celle de `Feature` décrit `upperBound` avec la valeur `-1` de texte `*` (clé `borne.illimitee`), héritée par `Attribute` et `Reference`. Les actions : une `Create` par référence de contenance (`Model.packages`, `Package.packages`, `classes`, `enums`, `dataTypes`, `Class.attributes`, `references`, `constraints`, `Enum.literals`), puis une seule `Delete` sans classe (la racine n'est jamais supprimable), toutes dans le menu contextuel de l'arbre, dans cet ordre. Les libellés couvrent, en `fr` et `en`, chaque classe concrète, chaque attribut (les formulaires sont déduits), les littéraux de `Severity`, les gabarits, les actions et le titre.

Ses tests vivent dans `ortelia-presentation` (ouverture par `AppState::open`, libellés de l'arbre, champs du formulaire, menus, enregistrement sur une copie dans un dossier temporaire puis compilation du fichier relu par `ortelia-model`) ; sa capture dans `ortelia-ui-egui` (`model_editor`).

## Risks / Trade-offs

- [Lancer l'éditeur sur `examples/model-editor` puis enregistrer réécrit `examples/annuaire/annuaire.model.json` dans la forme d'Ortelia] → `CLAUDE.md` le dit à côté de la commande de lancement, avec la copie à ouvrir ; les tests travaillent toujours sur une copie.
- [Renommer une classe dans l'éditeur ne met pas à jour les types qui la citent (`Reference.type`, `superClass` sont des textes) : le fichier enregistré peut ne plus se compiler] → connu, traité par l'incrément 10 (références non contenantes, renommage suivi) ; le scénario « Attribut renommé » ne renomme qu'un attribut que rien ne cite.
- [Un attribut sans valeur au milieu d'un gabarit laisse deux espaces (`{a} {b} {c}` sans `b`)] → accepté : seules les espaces de bord sont enlevées, la règle reste simple à prévoir ; à revoir si un vrai gabarit en souffre.
- [Le texte d'une valeur égal à la saisie d'une autre valeur (texte `0` pour `-1`) rend cette autre valeur impossible à saisir] → règle écartée (D6) ; la valeur reste modifiable par son propre texte et le cas relève d'une erreur de configuration visible à l'essai.
- [Toutes les captures existantes doivent rester identiques] → ce changement ne modifie pas le dessin de l'annuaire ; seule la capture `model_editor` est nouvelle.

## Migration Plan

`app.json` passe au format 0.12 sans migration (règle du projet) : `examples/annuaire/app.json` change de version seulement, et `cargo xtask gen-data --model annuaire` le recopie. `cargo xtask gen-schemas` régénère `schemas/app.schema.json`. Le format des fichiers de modèle ne change pas.
