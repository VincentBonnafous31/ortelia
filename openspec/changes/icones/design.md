# Design

## Context

Voir `proposal.md` (Why) pour la motivation, et les spécifications `icons`, `conditions` et les deltas pour les exigences. État du code qui oriente la conception :

- `ortelia-config` vérifie les présentations en `CheckedPresentation { label, tree, table, form, features }` (module `check`) ; `CheckedApp` trouve chaque section par `nearest_section` (la classe, puis ses ancêtres) : `label_of`, `table_of`, `form_of`, `tree_children`.
- `ortelia-service` ouvre une application (`AppContext::open`) : lecture de `app.json`, des modèles, vérification, puis lecture des sources. Ses erreurs : `OpenError::{Io, App, Model}`, rendues par `ToUserMessage`.
- `ortelia-presentation` nomme les objets par `ObjectLabels` (module `object_label`) : une règle par classe, préparée à la création du widget et au changement de langue ; le libellé d'une ligne visible est calculé à sa lecture (`TreeRef::label`).
- `ortelia_model::document::OwnedValue` est la forme possédée d'une `Value` (journal des changements), et `ortelia_model::value::parse_canonical` lit un texte dans la forme des fichiers de données.
- `ortelia-ui-egui` dépend d'`egui_extras` 0.37 sans feature par défaut. La feature `svg` d'egui_extras 0.37 apporte **resvg 0.45.1** (`default-features = false` : sans texte ni polices du système) et un chargeur d'images SVG (`loaders/svg_loader.rs`). Lu dans ses sources : quand les octets d'une URI sont déjà en mémoire (`Context::include_bytes`), le chargeur trame le SVG dans l'appel même (`ImagePoll::Ready`), à la taille demandée (`SizeHint`, en pixels physiques), et garde le résultat par URI et par taille.
- `egui::Image` (egui 0.37, `widgets/image.rs`) produit un nœud d'accessibilité de rôle `Image`, nommé par `alt_text` s'il y en a un ; `Image::paint_at` dessine sans réserver de place ni créer de nœud. AccessKit 0.24/0.25 a le rôle `Banner`.

## Goals / Non-Goals

**Goals:**
- Lire et valider chaque SVG une seule fois, à l'ouverture, dans `ortelia-service` ; aucun accès disque ensuite.
- Un rendu synchrone dès la première image, donc des captures d'images déterministes, sans image d'attente.
- Une icône d'objet calculée comme un libellé : règles préparées par classe, évaluées à la lecture des seules lignes visibles.
- Des conditions vérifiées une fois, évaluées sans allocation ni recherche de nom.

**Non-Goals:**
- Pas de cache des icônes calculées : une évaluation de quelques conditions par ligne visible est négligeable.
- Pas de chargeur d'images générique (fichiers, PNG, HTTP) : seuls les octets des icônes déclarées.
- Pas de description des conditions dans le métamodèle en fichier : elles restent descriptibles (polymorphisme par `_type_`, contenance), et le seront quand `app.json` sera édité par Ortelia.

## Decisions

### D1. SVG par egui_extras, octets lus par le service

Chaîne retenue :
1. `ortelia-service` lit le fichier de chaque icône (`folder.join(file)`) et l'analyse par `usvg::Tree::from_data(&bytes, &usvg::Options::default())`. Les octets sont gardés en `Arc<[u8]>`.
2. `ortelia-presentation` les transmet à l'interface (`AppState::icons()`), sans les interpréter.
3. `ortelia-ui-egui`, à la première image d'une application ouverte, appelle `egui_extras::install_image_loaders(ctx)` puis, pour chaque icône, `ctx.include_bytes(uri, bytes)` avec l'URI `bytes://ortelia/icon/<index>.svg` (l'extension `.svg` choisit le chargeur SVG ; l'indice évite tout caractère gênant d'un identifiant). Une icône se dessine par `egui::Image::new(uri).fit_to_exact_size(vec2(16.0, 16.0))` : egui demande au chargeur la taille en pixels physiques, d'où une icône nette à toute échelle.

`usvg` est ajouté au workspace à la version qu'utilise resvg dans egui_extras (0.45, `default-features = false`), pour une seule copie dans `Cargo.lock`. usvg n'est pas une bibliothèque d'interface (`cargo xtask check-layers` ne regarde que les préfixes `egui`, `eframe`, `epaint`, `winit`, `gpui`) : la couche 2 peut en dépendre. Sans la feature `text`, un élément `<text>` serait ignoré : les icônes d'Ortelia n'ont que des formes (l'`*` de `multiple` est un chemin), et `docs/essais/icones.md` le dit.

*Écartés* :
- le tramage par `resvg` dans `ortelia-presentation` et une texture fournie à l'interface : il faudrait gérer soi-même la taille en pixels et le facteur d'échelle, ce que fait déjà egui_extras ;
- des URI `file://` lues par le chargeur de fichiers d'egui_extras : lecture asynchrone (image d'attente dans la première image, captures instables), et un fichier fautif ne serait découvert qu'au dessin, pas à l'ouverture ;
- des PNG : flous à l'échelle 1,5 ou 2, et une image par taille.

L'essai (premières tâches) vérifie : icône présente dès la première image dans egui_kittest, capture identique d'une exécution à l'autre sous lavapipe, rendu à l'échelle 2 (32 pixels), et lisibilité en thème clair et sombre.

### D2. Erreurs des icônes

`ortelia-service` gagne `OpenError::Icons(Vec<IconError>)`, où `IconError { id, file, kind }` et `kind` vaut `Io { kind, message }` ou `InvalidSvg { detail }`. Toutes les icônes sont lues avant de conclure : les erreurs sont rassemblées (spécification `icons`). Le message à l'utilisateur (`IconError::user_message`, messages `config-icon-unreadable`, qui reprend le message de l'erreur système, et `config-icon-invalid` du catalogue `config.ftl`) cite le fichier et l'icône ; le détail anglais d'usvg ne va que dans le journal et le `Display`, comme le texte d'une erreur système.

Les icônes sont lues après la vérification de `app.json` (leurs identifiants sont vérifiés par `ortelia-config`) et avant les sources : une icône fautive est une erreur de configuration, qui empêche l'ouverture comme un `app.json` fautif.

### D3. Types de configuration (`ortelia-config`)

Fichier (`app.rs`) :

```rust
pub struct IconDef { pub id: String, pub file: String }

pub struct IconSectionDef {
    #[serde(default, rename = "default")]
    pub default_icon: Option<String>,   // `default` est un mot-clé de Rust
    #[serde(default)] pub rules: Vec<IconRuleDef>,         // { when, icon }
    #[serde(default)] pub decorations: Vec<DecorationDef>, // { when, icon, corner }
}

#[serde(tag = "_type_", deny_unknown_fields)]
pub enum ConditionDef {
    Compare { path: String, op: CompareOp, value: String },
    IsSet { path: String },
    And { conditions: Vec<ConditionDef> },
    Or { conditions: Vec<ConditionDef> },
    Not { condition: Box<ConditionDef> },
}
```

`Box` est nécessaire pour `Not` : un enum Rust est stocké par valeur, et un type qui se contient lui-même directement aurait une taille infinie ; `Box` est un pointeur possédant, comme un `std::unique_ptr` en C++ (en Java, toute référence l'est déjà). `Vec` est déjà une indirection pour `And` et `Or`. `CompareOp` (`EQ`…`GE`) et `Corner` (`topLeft`…, `bottomRight` par défaut) sont des enums serde, d'où une erreur de lecture qui cite la valeur inconnue. `FormWidget` gagne `banner: Option<bool>`.

Vérifié (`check.rs`, nouveaux modules `condition.rs` et `icon.rs`) :

```rust
pub struct IconId(pub usize); // indice dans CheckedApp::icons

pub enum CheckedCondition {
    Compare { attr: AttrId, op: CompareOp, value: OwnedValue },
    IsSet(AttrId),
    And(Vec<CheckedCondition>),
    Or(Vec<CheckedCondition>),
    Not(Box<CheckedCondition>),
}

pub struct CheckedIconSection {
    pub default_icon: Option<IconId>,
    pub rules: Vec<(CheckedCondition, IconId)>,
    pub decorations: Vec<CheckedDecoration>, // { condition, icon, corner }
}
```

La valeur d'un `Compare` est lue une fois par `parse_canonical`, selon le type de l'attribut, et gardée en `OwnedValue` (réutilisé de `ortelia_model::document`) : à l'évaluation, il n'y a plus ni texte ni nom. `CheckedPresentation` gagne `icon: Option<CheckedIconSection>`, et `CheckedApp` une méthode `icon_of(model, class)` par `nearest_section`, comme les autres sections, et `icons: Vec<CheckedIcon { id, file }>`. L'avertissement `ConfigWarning::UnusedIcon` est calculé après la vérification de toutes les présentations, comme celui des canaux inutilisés.

Nouvelles erreurs (`ConfigError`), chacune avec son message en français et en anglais et un exemple dans `message::samples()` : icône en double, icône inconnue, section `icon` vide, attribut inconnu d'une condition, valeur illisible, opérateur d'ordre sur un attribut sans ordre, liste vide d'un `And` ou d'un `Or`.

*Écarté* : un opérateur par genre (`Equals`, `Greater`…) : refusé par le porteur du projet au profit de `Compare` et `op`.

### D4. Évaluation des conditions (`ortelia-presentation`, module `condition`)

```rust
pub(crate) fn holds(condition: &CheckedCondition, store: &Store, obj: ObjectId) -> bool
```

Une fonction récursive sur l'enum, sans état. `Compare` lit `store.get(obj, attr)` ; une valeur absente (`Value::Unset`) rend faux. La comparaison se fait par genre de valeur : entiers, décimaux, dates (code entier qui garde l'ordre, voir `encode_date`) et dates-heures par leur ordre ; textes, booléens et littéraux par égalité (la vérification a déjà refusé un ordre sur eux). `And` et `Or` s'arrêtent au premier terme qui décide (`iter().all`, `iter().any`).

Le module est dans la présentation, et non dans `ortelia-config`, parce que les conditions serviront à la logique d'affichage (champs visibles, filtres, styles) ; la configuration ne fait que les vérifier.

### D5. Icône d'un objet (`ortelia-presentation`, module `object_icon`)

```rust
pub struct ObjectIcon {
    pub icon: Option<IconId>,
    pub decorations: Vec<(IconId, Corner)>,
}

pub(crate) struct ObjectIcons { sections: Vec<Option<CheckedIconSection>> } // par indice de classe
impl ObjectIcons {
    pub(crate) fn new(app: &CheckedApp, model: &Model, classes: &[ClassId]) -> ObjectIcons;
    pub(crate) fn icon(&self, store: &Store, obj: ObjectId) -> Option<ObjectIcon>;
}
```

Même forme que `ObjectLabels` : la section de chaque classe est cherchée une fois, à la création du widget (`icon_of`), puis l'icône d'une ligne visible est une évaluation. Contrairement au libellé, elle ne dépend pas de la langue : rien à refaire au changement de langue. `icon` rend `None` quand il n'y a ni icône ni décoration, pour que l'interface ne réserve pas de place.

Le `Vec` des décorations est alloué par ligne visible et par image ; vide, il n'alloue rien, et il y a au plus quelques dizaines de lignes visibles.

### D6. Arbre et bandeau

- **Arbre** (`tree.rs`) : `TreeView` garde un `ObjectIcons` des classes qu'il montre, à côté de son `ObjectLabels` ; `TreeRef::icon(row) -> Option<ObjectIcon>`.
- **Formulaire** (`form.rs`) : la vue garde `banner: bool` (de `FormWidget::banner`), un `ObjectLabels` et un `ObjectIcons` des classes qu'elle peut montrer (la classe déclarée et ses sous-classes, ou toutes les classes concrètes sans classe déclarée), relibellé au changement de langue comme l'arbre. `FormRef::banner() -> Option<Banner>` : `None` si le bandeau est retiré ; sinon `Banner { icon: Option<ObjectIcon>, label: Option<String> }`, vides sans objet montré. Libellé et icône lisent le Store, donc les valeurs du document et jamais la copie de travail.
- **Interface** : le bandeau est un `egui::Panel::top` de la vue, dessiné avant le `Panel::bottom` des boutons et la zone de défilement, dans un nœud de rôle `Banner` (`UiBuilder::accessibility_role`), où les tests cherchent son image et son libellé (la table et l'arbre montrent les mêmes noms). Il garde sa hauteur sans objet, pour que le formulaire ne saute pas à la première sélection. Le libellé est un `Label` en `RichText::strong()`.
- **Dessin d'une icône** (nouveau module `icon` de `ortelia-ui-egui`, partagé par l'arbre et le bandeau) : l'icône de base par `ui.add(Image)` (16 × 16, un nœud `Image`, sans `alt_text` : décorative, le libellé qui suit nomme déjà l'objet), puis chaque décoration par `Image::paint_at` dans un carré de 9 points, collé au coin demandé du carré de l'icône. Sans icône de base mais avec des décorations, la place de 16 points est réservée par `allocate_exact_size`. Dans l'arbre, l'icône vient après le triangle et avant le libellé, dans la même cellule.

### D7. Icônes dessinées

SVG 16 × 16 (`viewBox="0 0 16 16"`), formes simples, couleurs moyennes et contour plus sombre : lisibles sur le fond sombre (`#1b1b1b` environ) comme sur le fond clair d'egui. Un genre par couleur et par forme, pour qu'on les distingue aussi en niveaux de gris : modèle (boîte), package (dossier), classe (rectangle à bandeau), classe abstraite (même forme, contour en pointillés, intérieur clair), énuméré (liste à puces), type de donnée (losange), attribut (pastille), référence (flèche), contrainte (cadenas), littéral (petit carré), `multiple` (`*` en chemin, sur pastille pour rester lisible par-dessus une icône). Pour l'annuaire : annuaire (carnet), personne (buste). Aucun dessin d'EMF n'est repris ni décalqué.

### D8. Exemples

- `examples/model-editor/app.json` : section `icon` sur `Model`, `Package`, `Class` (règle `abstract` `EQ` `true`), `Enum`, `DataType`, `Constraint`, `EnumLiteral`, et sur `Attribute` et `Reference`, chacune avec la décoration `multiple` de condition `Or(upperBound EQ -1, upperBound GT 1)`. La décoration est répétée dans les deux sections, puisqu'une section est prise en entier (spécification `class-presentations`) : c'est le prix d'une règle d'héritage simple et commune à toutes les sections.
- `examples/annuaire/app.json` : `Annuaire` et `Personne` ; `Racine` reste sans icône, ce qui montre une ligne sans place réservée.
- `xtask gen-data --model annuaire` recopie le dossier `icons/` à côté de `app.json`.

## Risks / Trade-offs

- [Le chargeur SVG d'egui_extras pourrait devenir asynchrone dans une version future] → l'essai et un test egui_kittest vérifient l'image dès la première image ; une montée d'egui qui le casse fera échouer ce test.
- [Deux copies de usvg si la version du workspace diffère de celle de resvg] → même version que celle d'egui_extras ; vérifier `cargo tree -d -p ortelia` après l'ajout.
- [Un SVG valide pour usvg mais qui ne dessine rien (texte sans polices, dimensions nulles)] → les icônes d'Ortelia sont vérifiées par les captures ; un tel fichier d'un utilisateur s'affiche vide sans erreur, limite notée dans l'essai.
- [Toutes les captures de l'annuaire changent (icônes, bandeau)] → les régénérer dans WSL2 et regarder chaque nouvelle image avant de la versionner.
- [Une section `icon` redéclarée perd les décorations de la classe mère] → voulu et spécifié ; une composition plus fine (décorations héritées à part) pourra venir si le mode design le demande.
- [Thème clair vérifié par une seule capture] → les icônes sont dessinées pour les deux thèmes ; la capture `model_editor_light` couvre l'essentiel des icônes de l'éditeur.

## Migration Plan

`app.json` passe au format 0.13, sans migration : les deux exemples, les `app.json` écrits dans les tests et les fichiers recopiés par `gen-data` sont mis à jour dans le même changement. Un `app.json` 0.12 est refusé avec une erreur qui cite les deux versions.
