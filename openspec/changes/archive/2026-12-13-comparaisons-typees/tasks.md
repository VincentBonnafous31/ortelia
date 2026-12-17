# Tâches

## 1. Format et conditions (`ortelia-model`, `ortelia-config`)

- [x] 1.1 Ajouter les opérateurs permis par type (`CompareOp::allowed_for`, `allowed`, `in_allowed`, sur `AttrType`) et remplacer `UnorderedComparison` par `OperatorNotAllowed` dans la vérification de `Compare` et `CompareAttributes` ; messages (`model.ftl`, français et anglais) et exemples ; tests « Ordre sur un texte », « Différent d'un booléen », « Différent d'un littéral », « Ordre de deux booléens », couverture des textes au vert.
- [x] 1.2 Ajouter `CONTAINS` et `STARTS_WITH` (`#[serde(rename = "STARTS_WITH")]`), leur vérification et leur évaluation ; tests « Opérateurs de texte lus », « Contient sur un entier », « Contient sur un type de donnée texte », « Texte qui contient », « Texte qui commence par un autre ».
- [x] 1.3 Ajouter la condition `In` (`ConditionDef::In`, `InValueDef`), sa vérification (`InNotAllowed`, `EmptyList`, `InvalidValue` située), son évaluation, avec la copie de travail ; tests « Valeur parmi lue », « Valeurs d'un In en textes refusées », « Valeur parmi des décimaux », « Valeur illisible dans une liste », « Valeur parmi une liste vide », « Valeur parmi des littéraux ».
- [x] 1.4 Exposer `resolve_attribute` (D3), bâtie sur le `Checker` ; tests du scénario « Attribut et type désignés par un chemin » (attribut, type de donnée, à travers une référence, liste dans un chemin).
- [x] 1.5 Passer les fichiers de modèle au format 0.7 et `app.json` au format 0.22 (constantes, exemples, fichiers des tests), régénérer les schémas (`cargo xtask gen-schemas`) ; tests « Version inconnue » et « Ancienne version », `cargo xtask gen-schemas --check` au vert.

## 2. Métamodèle

- [x] 2.1 Décrire `In` (après `Compare`), `InValue` (après `Among`) et les littéraux `CONTAINS`, `STARTS_WITH` dans `metamodel.model.json`, `Model.formatVersion` à `0.7` par défaut ; réécrire `facetteMin` et `facetteMax` avec `In` ; tests `metamodel_schema` (dont `values` → `InValue`), « Contrainte et conditions », « Valeur par défaut égale à la version lue », « Valeur parmi à travers une référence », et les scénarios de « Facettes selon le type de base dans les données » inchangés.
- [x] 2.2 Faire lire `In` par la conversion de l'analyse (`compilation-tolerante`) ; test d'égalité des `ModelFile` des trois exemples au vert, `metamodel.model.json` compris.

## 3. Éditeur : présentation et textes

- [x] 3.1 Ajouter à `examples/model-editor/app.json` les libellés (français, anglais) des littéraux `CONTAINS`, `STARTS_WITH`, des classes `In` et `InValue` et de leurs propriétés, les gabarits et les présentations de `In` et `InValue` ; ajouter `value-true` et `value-false` à `ui.ftl` ; tests « Classes d'une condition », « Classes en anglais » (`form-contents`), « Valeur parmi construite » (sans typage encore : valeurs saisies en texte), ouverture de l'éditeur sans avertissement en `fr` et `en`.
- [x] 3.2 Garder la correspondance objet `Class` → classe compilée dans l'analyse (`Analysis::class_of_object`) et la classe de contexte d'une condition (D4) ; tests « Contrainte d'une classe » et « Classe renommée sans appliquer ».

## 4. Éditeur : champs typés (`ortelia-presentation`)

- [x] 4.1 Créer `form::typing` : classes de condition du métamodèle intégré retrouvées à l'ouverture, champs typés (`Typed`) calculés pour chaque ligne avec les lignes, consulté par `FormRef` pour la valeur montrée, la lecture et l'écriture du champ `value` (D5) ; tests « Éditeur de modèles », « Classe homonyme d'une application », « Nombre décimal en français », « Date choisie dans le calendrier », « Littéral choisi dans une liste », « Booléen choisi dans une liste », « Valeur illisible », « Chemin non résolu », et « Liste d'un booléen » (`ui-texts`).
- [x] 4.2 Filtrer la liste `Opérateur` par type et remettre l'opérateur à `EQ` quand le chemin change (D6) ; tests « Opérateurs d'un entier », « Opérateurs d'un booléen et d'un énuméré », « Opérateurs d'un texte » (`model-editor`), « Texte remplacé par un entier », « Opérateur encore permis ».
- [x] 4.3 Montrer les valeurs d'un `In` sur un énuméré en cases des littéraux (D7, `RowLine::literals`, `FormIntent::ContentLiteral`) ; tests « Cases cochées », « Cocher et décocher », « Valeur qui n'est pas un littéral », « Valeurs d'un entier ».
- [x] 4.4 Filtrer la boîte de choix de `other` d'une `CompareAttributes` par type (D8) ; test « Bornes d'une propriété ».

## 5. Interface (`ortelia-ui-egui`)

- [x] 5.1 Dessiner les cases des littéraux dans une ligne (une `Checkbox` nommée par le littéral, intention à chaque clic) ; tests egui_kittest : affichage des cases cochées, clic → `ToggleLiteral`, champ de nombre et calendrier d'une ligne `Comparaison` typée.
- [x] 5.2 Captures : nouvelle capture `model_editor_in_literals` ; mettre à jour `model_editor_constraint` (valeur `-1` dans un champ de nombre) après avoir regardé l'image (`UPDATE_SNAPSHOTS=1`) ; scénario « Cases des littéraux rendues » au vert sous lavapipe.

## 6. Documentation

- [x] 6.1 Mettre à jour `CLAUDE.md` (formats 0.7 et 0.22, condition `In`, opérateurs de texte, champs typés de l'éditeur, exemples), `docs/feuille-de-route-annuaire-design.md` (incrément 15 : `comparaisons-typees`), `docs/feuille-de-route-editeur-modeles.md` (retours sur les comparaisons traités) et `docs/architecture-couches.md` (décisions D1 à D8) ; relire que les noms cités existent.

## 7. Vérifications

- [x] 7.1 `/code-review` sur le diff, puis `/simplify`.
- [x] 7.2 `/verifier` (`tools/check.sh` : format, Clippy Linux et Windows, tests, captures, règle des couches, schémas, test de fumée) au vert.

## 8. Retours du test manuel

- [x] 8.1 Valeur vidée (retirée d'une valeur parmi) quand elle ne se lit plus selon le nouveau chemin ; opérateur `=` par défaut (`defaultValue` de `op` dans le métamodèle) et liste `Opérateur` cachée pour un type qui ne permet que lui (booléen) ; entrée « parmi… » de la liste des opérateurs d'un `Compare` qui la change en `Valeur parmi` (chemin gardé, valeur en première valeur) ; texte `operator-among` ; tests « Opérateur d'un booléen », « Valeur parmi depuis les opérateurs », listes d'opérateurs mises à jour.

## Workflow follow-up

- Essai manuel dans l'éditeur (`/lancer` sur une copie de `examples/model-editor`) : comparaison d'une date, d'un énuméré, valeur parmi en cases.
- Archiver le changement (`/openspec-archive-change`) après validation par le porteur du projet.
