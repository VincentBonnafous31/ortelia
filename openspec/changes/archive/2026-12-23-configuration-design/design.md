# Conception : la configuration éditée dans la fenêtre de design

## Context

Motivation et périmètre : `proposal.md`. État de départ :

- L'application de design (`crates/ortelia-service/builtin/design/`) s'ouvre par `AppContext::open_design(modèle)`, qui donne son emplacement à la source `modele`. `ortelia:app` décrit `app.json`, et l'éditeur d'essai de l'incrément 18 l'édite déjà comme des données, avec un formulaire par classe.
- La vérification (`AppFile::check`) rend toutes les erreurs, mais sans position exploitable : quelques variantes ont un texte comme `form.elements[2]`, les autres citent des noms.
- `ValidationState` valide le document à chaque révision, et y mêle les erreurs de compilation des modèles, rangées par objet (`validate_with`).
- Le module `preview` suppose que le modèle est la seule source modifiable de l'application de design.
- Appliquer un champ de contenu remplace toute la branche copiée (`Draft`, puis `Edit::replace`).

Les numéros de décision suivent ceux de `docs/architecture-couches.md`.

## Goals / Non-Goals

**Goals :**
- éditer `app.json` avec les mécanismes existants : source, présentations, actions, validation ;
- une seule vérification de la configuration, celle de l'ouverture, qui dit en plus où est l'erreur ;
- aucun `app.json` écrit qui empêcherait l'ouverture sans que l'utilisateur l'ait accepté.

**Non-Goals :**
- appliquer la configuration éditée à l'application ouverte (`apercu-configuration`) ;
- rendre la vérification tolérante aux objets incomplets, comme la compilation des modèles.

## Decisions

### D235. `application`, source de l'application de design

`editor.model.json` importe `ortelia:metamodel` puis `ortelia:app`, et `Workspace` reçoit la référence de contenance facultative `application`. La source `application`, de cible `/application`, n'a pas de fichier, comme `modele`. `open_design(modèle, configuration: Option<&Path>)` donne les deux emplacements ; un fichier donné et absent est une erreur d'ouverture. `AppContext` garde le chemin de son `app.json`, qu'il ne connaissait que par son dossier.

La configuration est facultative pour que l'éditeur de modèles des tests et des captures reste ouvert sur un modèle seul, sans changer ses scénarios. Sans configuration, la source est laissée de côté à l'ouverture : la règle d'une source sans fichier créerait sinon une `Application` vide.

L'arbre montre `model`, `application`, `baseTypes`, puis `imported`. L'application vient après le modèle : dépliée à l'ouverture, elle a plus de trente enfants pour l'annuaire et pousserait le modèle hors de la vue.

*Alternative écartée* : une classe `DesignWorkspace` dans un second fichier de modèle, comme `ConfigWorkspace`. Elle n'éviterait que deux scénarios à modifier.

### D236. Un nœud pour ce que d'autres désignent

Un champ de contenu appliqué remplace ses objets : une référence venue d'ailleurs vers l'un d'eux ne se retrouve que par son nom. Renommer un canal dans une ligne de contenu casserait donc les `send` et `receive` qui le désignent, alors que renommer son nœud les suit.

- **Nœud de l'arbre** : langue, icône, source, canal, action, présentation et ses sections, jeu, sélecteur, fenêtre, vue, split, libellé, élément de formulaire.
- **Formulaire du conteneur** : tout ce que rien ne désigne et qui n'est qu'une partie de son conteneur. En table quand toutes les lignes ont les mêmes colonnes (colonnes et tri d'une table, colonnes d'une grille, textes d'un libellé), en lignes sinon (menus, conditions, widgets, règles d'icône, descripteurs, enfants d'arbre).

Les éléments d'un formulaire restent des nœuds, alors que rien ne les désigne : en lignes, chaque champ en prendrait cinq (cellule, cellule du libellé, widget, condition). Leur ordre ne se change donc pas encore.

Le modèle de l'application (`ModelSection`) est une ligne du formulaire de l'application.

### D237. Widget `ContentTable`, déclaré

`FieldWidget::ContentTable`, sans option ; `app.json` passe au format 0.29. Le nom `Table` est pris par le widget de vue, et les classes de `ortelia:app` portent le nom de leur `_type_` (D228).

Déclaré, et non déduit de la forme du contenu : la configuration dit ce qui s'affiche. La vérification l'accepte pour une liste dont une seule classe concrète convient, sans référence de contenance. Un contenu imbriqué n'aurait pas de place dans une cellule.

Une erreur `ConfigError::ContentTableTarget` porte la raison ; `ConfigError::ContentWidget` reste celle des autres widgets.

### D238. Contenu en table

Dans `ortelia-presentation`, `ContentCell` gagne `table`, un booléen, et `FormRef::content_columns` donne les colonnes. Ce sont les champs du `RowForm` de la classe unique, avec leurs libellés. Les lignes restent des `ContentLine::Row` : brouillon, intentions, validation et boutons sont ceux des lignes (D121 à D131), rien n'est écrit deux fois. `RowLine::fields` donne déjà les champs visibles de chaque objet : une colonne absente de cette liste est une cellule vide.

Dans `ortelia-ui-egui`, `form::content` a une seconde fonction de dessin. La largeur d'une colonne est la plus grande de son en-tête et de ses cellules (`row_field_width`), calculée avant de dessiner. Chaque cellule est une boîte de cette taille, dessinée par le même `draw_cell` que dans une ligne. Les identifiants viennent des indices de ligne et de colonne : la copie du contenu au premier caractère garde le focus.

`egui::Grid` est écarté : il mesure ses colonnes à l'image précédente, ce qui fait sauter la première, et les captures. `TableBuilder` l'est aussi : il a sa propre zone de défilement, alors que le formulaire défile déjà.

Dans une ligne d'un autre contenu, le widget est ignoré et le contenu se montre en lignes.

### D239. Position des erreurs : un collecteur

Les fonctions de vérification reçoivent aujourd'hui `errors: &mut Vec<ConfigError>` (une quarantaine de paramètres, environ 90 ajouts). Elles reçoivent à la place un collecteur, qui tient la position courante :

```rust
pub struct Located<T> { pub at: Location, pub what: T }
pub struct Location { steps: Vec<Step>, key: Option<String> }   // presentations[2].table, `class`

let errors = &mut errors.at("columns[1]");       // presentations[2].table.columns[1]
errors.push("path", ConfigError::UnknownColumn { .. });
```

`at` rend un collecteur placé plus bas, qui ajoute à la même liste et que la fin du bloc abandonne, comme un objet RAII en C++ : tant qu'il vit, le compilateur refuse l'usage de celui du dessus, donc aucune erreur ne prend une mauvaise position, et un `continue` ou un `return` n'a rien à défaire. `at_root` place une erreur trouvée ailleurs que là où elle est (raccourci déjà pris, enfant d'un arbre de la fenêtre).

`AppFile::check_located` rend des `Located<ConfigError>`. `AppFile::check` garde sa signature et n'en donne que les erreurs : l'ouverture, l'aperçu et les tests existants ne changent pas. Les avertissements de `CheckedApp` deviennent des `Located<ConfigWarning>`.

Un test par famille d'erreurs donne la position attendue de chaque variante. Un autre parcourt les exemples de `message::samples()` et échoue pour une variante sans position testée.

*Alternative écartée* : retrouver l'objet d'après les noms cités par l'erreur. Deux colonnes de même chemin, ou deux jeux de même nom, ne se distinguent pas.

### D240. De la position à l'objet

`Location` se suit depuis l'objet `Application` du document : chaque étape est une référence de contenance de sa classe, prise par son nom, et l'indice un rang dans la liste. Les noms sont ceux des clés, ce que garantit le test de conformité au schéma (D233), et l'ordre est celui de l'écriture. La clé finale est un attribut ou une référence de la classe atteinte ; sans correspondance, le problème porte sur l'objet.

L'objet `Application` est reconnu par sa classe, celle d'`ortelia:app` : `Model::metamodel_class` devient `Model::builtin_class(BuiltinModel, nom)`. Une application qui n'importe pas `ortelia:app` ne paie rien.

### D241. Vérification à chaque révision

Module `configuration` de `ortelia-presentation`, appelé par `ValidationState::refresh` :

1. La branche de l'`Application` est écrite en JSON (`write_json`) et lue par `AppFile::parse`. Une lecture impossible est un problème de l'application, sauf si la validation y signale déjà une valeur obligatoire absente, qui l'explique.
2. Si les modèles n'ont pas d'erreur, `check_located` la vérifie contre le modèle de l'analyse (`Analysis::whole`), et le fichier de `model.file` est comparé à celui de la source `modele`.
3. Les erreurs et les avertissements, placés par D240, passent à `validate_with` avec ceux de la compilation. Celle-ci les range dans l'ordre du document et tait ceux que la validation signale déjà.

L'étape 2 demande de connaître les erreurs de validation, donc une première validation. La seconde n'a lieu que si la configuration a des problèmes.

L'aller-retour JSON est voulu : ce qui est vérifié est exactement ce qui serait écrit, par la seule lecture qui ouvre une application. Une conversion directe du Store en `AppFile` serait une seconde lecture à tenir à jour. Son coût (quelques dizaines de kilo-octets) a été mesuré en release dans WSL2, sur la configuration de l'application de design, la plus grande du dépôt : 2 ms, sur 2,6 ms pour toute la validation.

Le résultat garde l'un de trois états : non vérifiée, valide, ou empêche l'ouverture. Une lecture impossible donne le troisième même quand les modèles ont une erreur.

### D242. Genre de problème

`ProblemKind::Configuration(UserMessage)` : `ortelia-model` ne connaît pas `ConfigError`, d'une couche au-dessus, mais bien `UserMessage`. Le message est rendu par les catalogues existants, sans texte nouveau par erreur, et suit la langue sans nouvelle vérification. La sévérité est celle du problème.

### D242 bis. Noms en double

`ElementLabel.element` désigne un `ModelElement` : les propriétés et les littéraux du modèle édité deviennent désignables, et deux propriétés de même nom sont des identifiants en double. Les règles existantes s'appliquent sans changement ; l'erreur de compilation « déjà déclaré » est donc tue, comme pour deux classes. Les scénarios de `model-analysis` qui prenaient cet exemple en prennent un autre.

### D243. L'aperçu et la source du modèle

`preview` et `design` nomment désormais la source `modele` au lieu de prendre la première modifiable : dates de lecture et d'écriture (`model_times`), modèle modifié (`model_leaves_data`). `edited_model` ne compte que les erreurs hors de la branche de l'`Application`.

L'aperçu reste vérifié contre le `app.json` de l'ouverture. Aucun problème de la configuration éditée ne le fige donc, même s'il empêcherait l'ouverture. Avec `apercu-configuration`, seul un tel problème le figera.

### D244. Enregistrer une configuration qui empêche l'ouverture

La question se pose quand l'état de D241 est « empêche l'ouverture », quelle que soit la source modifiée : supprimer un attribut dans le modèle peut suffire. Une nouvelle boîte, `DialogKind::InvalidConfiguration`, ne s'ouvre que si aucune autre ne le ferait. Les boîtes qui proposent déjà d'écrire (modifications non enregistrées, modèle avec les données, enregistrer avant de recharger) portent la phrase en plus. Une seule question, donc, et aucune suite à reprendre entre deux boîtes.

Un modèle en erreur s'enregistre toujours sans question (`model-analysis`), et sa configuration n'est alors pas vérifiée.

### D245. Actions de l'éditeur

Une action `Create` par référence de contenance de l'arbre et par classe concrète, une quarantaine en tout, dans le menu « Nouveau » de l'arbre. Le menu contextuel élague déjà les entrées et les sous-menus sans objet pour la sélection (D81). Les actions, les sources et les libellés ont chacun un sous-menu. `supprimer` sert aussi à la configuration ; l'`Application`, objet d'une source simple, n'est pas supprimable. La fenêtre l'est, et se recrée.

`recharger-configuration` est une action `ReloadSource`, grisée sans emplacement.

### D246. Fin de l'éditeur d'essai

`test-apps/config-editor/`, `copy_config_editor`, `copy_config_editor_on_design` et la commande `config-editor` sont supprimés ; `ortelia-service` ne sert plus à `xtask` que dans ses tests, donc en dépendance de développement. Leurs tests passent sur la fenêtre de design : aller-retour des deux configurations (D233), textes montrés, renommage suivi. L'application de design s'ouvre pour cela sur sa propre configuration, copiée dans un dossier temporaire.

## Risks / Trade-offs

- [Renommer une classe fige l'aperçu, qui suit le `app.json` de l'ouverture : les données ne sont pas converties, et un fichier qui nomme cette classe dans `_type_` ne se lirait plus après l'enregistrement du modèle] → le cas existe déjà, et la barre d'état le signale ; `apercu-configuration` le supprime. À livrer avant de clore l'incrément.
- [Après l'enregistrement d'un renommage, l'avertissement de sortie dit que le modèle ne correspond plus à `app.json`, ce qui n'est vrai que de celui de l'ouverture] → accepté jusqu'à `apercu-configuration`, plutôt qu'un texte provisoire.
- [Un objet incomplet masque les autres erreurs de la configuration] → son propre problème est signalé, et les autres reviennent une fois qu'il est complet.
- [Une condition ajoutée à la configuration reste incomplète, son chemin n'étant pas modifiable] → `chemins-configuration` ; on peut la retirer.
- [Une centaine de positions à écrire à la main] → un test échoue pour toute variante sans position testée.
- [Un identifiant de la configuration qui contient un point est accepté par l'ouverture et signalé par la validation] → gardé : le signalement ne bloque rien, et le format ne change pas.

## Migration Plan

Pas de migration automatique : les `app.json` du dépôt changent de version dans le changement. Pour un `app.json` au format 0.28 d'un utilisateur, seule la version est à changer.
