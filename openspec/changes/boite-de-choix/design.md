# Conception : boîte de choix dans le modèle (`boite-de-choix`)

## Context

Voir `proposal.md` pour le pourquoi. État du code qui guide l'approche :

- **Présentations.** Toute la recherche d'une section passe par une seule fonction de `ortelia-config`, `nearest_section` (`check.rs`), qui parcourt la classe puis ses ancêtres dans un `HashMap<ClassId, CheckedPresentation>`. Ses appelants sont `label_of`, `table_of`, `form_of`, `tree_children`, `icon_of` et `feature_of`. La présentation (`ortelia-presentation`) les appelle quand elle prépare une vue : `ObjectLabels::new`, `ObjectIcons::new`, `FormView::build_forms`, `TreeView::new`, la table.
- **Arbre de la fenêtre.** `TreeView` (`ortelia-presentation/src/tree.rs`) est bâti sur l'identité des objets : nœuds dépliés (`HashSet<ObjectId>`), sélection, dépliage des ancêtres de contenance à la réception d'un canal, place laissée par une suppression. L'interface le dessine comme une table d'une colonne (`ortelia-ui-egui/src/tree.rs`, `draw_tree` et `draw_node`).
- **Boîtes.** Les boîtes actuelles (`DialogKind`) ne portent que des textes et des boutons, dessinés par `egui::Modal` (`dialogs.rs`). La boîte de choix de fichier est un autre modèle : une demande que la présentation émet et dont la réponse revient comme une intention.
- **Champs.** Un champ du formulaire, dans l'objet montré comme dans une ligne de contenu, est dessiné par les mêmes `draw_field` et `draw_link_list`. Ses intentions se construisent par `FormRef` (`type_intent`, `link_intent`…). Une saisie va à la copie de travail ou au brouillon d'un contenu (D121).
- **Descripteurs de propriété.** `CheckedFeature` est indexé par `AttrId`, et seuls les attributs sont décrits.

## Goals / Non-Goals

**Goals:**
- Une recherche des sections par jeu de présentations, sans coût par image : elle se fait quand une vue se prépare, comme aujourd'hui.
- Un arbre de choix séparé de `TreeView`, qui partage seulement le dessin d'une ligne.
- Une réponse écrite par les intentions existantes du formulaire : aucun nouveau chemin d'écriture dans la copie de travail ou le brouillon.
- Une conception qui laisse entrer la sélection multiple : une clé `multiple` s'ajoutera au sélecteur sans casser le format, et la réponse interne (`Answer`) deviendra une liste.

**Non-Goals:**
- Le clavier dans la boîte, sauf Échap : pas de flèches ni d'Entrée pour l'instant.
- Une boîte de choix ouverte ailleurs que depuis un champ du formulaire, par une action par exemple.
- Les jeux dans les boîtes de texte de l'application (validation, confirmation d'une suppression) : elles restent dans le jeu par défaut.

## Decisions

### D132. Jeux de présentations dans `ortelia-config`

- **Données.** `CheckedApp::presentations` devient une liste de jeux vérifiés : `Vec<CheckedSet>`, indexée par `SetId`, un entier enveloppé (comme `ClassId`), où `SetId::DEFAULT` désigne le jeu par défaut. Un `CheckedSet` a :
  - son nom (`None` pour le défaut) ;
  - son parent (`Option<SetId>`, `None` pour le défaut) ;
  - ses présentations (`HashMap<ClassId, CheckedPresentation>`, comme aujourd'hui).
- **Recherche.** `nearest_section` prend le jeu. Elle parcourt la chaîne des jeux (le jeu, son parent, … , le défaut) et, pour chacun, la classe puis ses ancêtres. Elle rend la première section trouvée : le jeu passe avant la classe (décision de l'exploration). Les accesseurs (`label_of`, `form_of`, `table_of`, `tree_section`, `icon_of`, `feature_of`) reçoivent un `SetId`. C'est le patron « chaîne de responsabilité » de Java, appliqué deux fois.
- **Vérification.** Elle se fait en trois temps :
  1. lire les noms et refuser les doublons ;
  2. résoudre les `extends` et refuser les cycles, par un parcours des parents avec un ensemble des jeux vus ;
  3. vérifier les présentations de chaque jeu par la fonction actuelle (`check_presentations`), jeu par jeu.

  Une erreur trouvée dans une présentation d'un jeu nommé, ou dans l'arbre d'une vue qui en vient, est enveloppée par `ConfigError::InSet { set, error }`, qui nomme le jeu ; celles du jeu par défaut restent telles quelles.

  Les clés de libellé des formulaires sont prises dans tous les jeux, pour la vérification des libellés dans chaque langue.
- **Alternative écartée : aplatir chaque jeu à l'ouverture**, une table (jeu, classe) → sections déjà résolues. On lirait plus vite, mais on ne lit qu'à la préparation d'une vue. La table coûterait en mémoire et ferait une seconde représentation à garder cohérente.

### D133. Jeu d'une vue

- **Configuration.** Les widgets `Tree`, `Table` et `Form` reçoivent `presentations: Option<String>`, vérifié contre les noms des jeux et rendu en `SetId` dans la vue vérifiée (`CheckedTreeView`, `CheckedTableView`, `CheckedFormView`).
- **Présentation.** `TreeView::new`, la table et `FormView::new` passent ce `SetId` à tout ce qu'ils préparent : `ObjectLabels`, `ObjectIcons`, formulaires, descripteurs, bandeau et listes des références. Le changement de langue (`relabel`) garde le jeu de chaque vue.
- **Le reste de l'application** (boîte de validation, confirmation d'une suppression, libellés des problèmes) reste dans le jeu par défaut : ces textes ne dépendent pas d'une vue.

### D134. Enfants d'arbre par chemin

- **Format.** `TreeChildDef { path: String, inline: Option<bool>, when: Option<ConditionDef> }` remplace `{ reference }`. On garde un objet plutôt qu'une chaîne, comme le prévoyait le commentaire de `TreeChildDef`.
- **Vérification.** Elle donne `CheckedTreeChild { links: Vec<RefId>, inline: bool, when: Option<CheckedCondition> }` :
  - chaque maillon est une référence de la classe atteinte, héritées comprises, tous simples sauf le dernier ;
  - `when` est vérifiée contre la classe de la présentation par `check_condition` de `ortelia-model`, et ses erreurs sont situées dans l'enfant (`tree.children[1].when`), comme pour `visible` ;
  - un même chemin ne figure pas deux fois.
- **Lecture.** `CheckedPresentation::tree` devient `Option<Vec<CheckedTreeChild>>`. `CheckedApp::tree_children(model, set, class) -> Vec<RefId>` reste l'accès de l'arbre de la fenêtre : il rend le seul maillon de chaque enfant, ce que garantit D135. L'arbre de choix lit la section entière (`tree_section`).

### D135. Arbre de la fenêtre limité aux enfants de contenance

Pour chaque vue `Tree` de la fenêtre, la vérification parcourt les sections `tree` de la chaîne de son jeu, pour toutes les classes. Elle refuse tout enfant qui a plus d'un maillon, un maillon non contenant, `inline` ou `when`. L'erreur `ConfigError::WindowTreeChild { view, class, path }` est située, avec son message dans `config.ftl`. L'erreur actuelle « enfant non contenant » d'une présentation disparaît : un jeu de choix peut suivre une référence non contenante.

Alternative écartée : généraliser `TreeView` à l'identité par chemin (exploration, option b). Il faudrait redéfinir la sélection partagée avec la table, la réception d'un canal, la création et la suppression, pour un besoin qui n'existe pas encore.

### D136. Sélecteurs et descripteurs

- **Format** (`ortelia-config`) :
  - `ChooserDef { id, presentations: Option<String>, source: String, selectable: Vec<SelectableDef>, result: ChooserResult }` ;
  - `SelectableDef { class: String, when: Option<ConditionDef> }` ;
  - `ChooserResult` est un enum `Path | Objects`, lu par serde comme un littéral.
- **Version vérifiée.** `CheckedChooser` a :
  - `id` et `set: SetId` ;
  - `source: ChooserSource`, l'un de `Shown` (`.`), `Container` (`..`) ou `Absolute(Vec<RefId>)`, vérifié comme les données d'un arbre ;
  - `selectable: Vec<(ClassId, Option<CheckedCondition>)>` ;
  - `result`.

  Les sélecteurs sont rangés dans `CheckedApp::choosers` et désignés par un `ChooserId`.
- **Descripteurs.** `CheckedFeature` est indexé par `Feature` (l'enum `Attribute`/`Reference` de `ortelia-model::validation`), et non plus par `AttrId`, et reçoit `chooser: Option<ChooserId>`. Une entrée de référence n'a que `chooser`, et la vérification en refuse `editable` et `values`.
- **Compatibilité.** Un sélecteur `Path` décrit un attribut de type `String`, ou un type de donnée de base `String`. Un sélecteur `Objects` décrit une référence non contenante simple, dont la classe cible est une classe mère, ou la classe même, de chaque classe choisissable.
- **Place du sélecteur.** Le descripteur, et non le champ, cite le sélecteur. Ainsi un formulaire déduit (les conditions de l'éditeur n'en déclarent pas) a son bouton sans déclarer de formulaire, et un jeu peut changer de sélecteur pour une même propriété.
- **Alternative écartée : une clé `chooser` sur l'élément `Field`.** Elle obligerait à déclarer un formulaire pour chaque classe de condition, sept dans l'éditeur, pour un seul bouton.
- **Sélection multiple, plus tard.** Une clé facultative `multiple` (faux par défaut) s'ajoutera à `ChooserDef` sans casser le format.

### D137. Arbre de choix (`ortelia-presentation`, module `chooser`)

- **État.** `ChooserState`, gardé par `AppState` tant que la boîte est ouverte, contient :
  - le champ qui l'a ouverte (`Opener`) : la vue, son propriétaire (`Owner` : objet montré ou ligne) et sa propriété (`Feature`) ;
  - le sélecteur et l'objet source ;
  - les chemins dépliés (`HashSet<RowPath>`) et la sélection (une ligne au plus : `Option<RowPath>`, avec son état choisissable) ;
  - les lignes visibles (`Vec<ChoiceRow>` : chemin, dépliable, dépliée, choisissable) ;
  - son numéro d'ouverture, compté par `AppState` (voir D139).

  Le titre n'y est pas gardé : c'est le libellé du champ, lu dans le formulaire à chaque lecture, donc dans la langue courante.
- **Identité des lignes.** `RowPath` est un `Vec<ObjectId>` de la racine à la ligne. Un `Vec` d'éléments hachables est lui-même hachable : `HashSet<Vec<ObjectId>>` équivaut à un `Set<List<Long>>` de Java. Les chemins sont courts, et seuls les nœuds dépliés et la sélection en gardent un.
- **Arbre préparé.** Pour chaque sélecteur, `ChooserTree` est préparé à l'ouverture de l'application : les enfants de chaque classe dans le jeu du sélecteur (la section `tree` de la classe la plus proche qui la déclare, ou les références de contenance), cherchés une fois et non à chaque ligne, et les libellés et icônes (voir plus bas).
- **Lignes.** Elles sont calculées comme celles de `TreeView` : un parcours en profondeur, par une pile explicite, des seuls nœuds dépliés, refait à chaque dépliage. Les enfants d'une ligne repliée ne sont cherchés que jusqu'au premier, pour son triangle. Les enfants d'un objet suivent la section `tree` de sa classe dans le jeu du sélecteur :
  - pour chaque enfant, `when` est évaluée par `condition::Evaluator` sur le document, sans copie de travail ;
  - les maillons sont suivis comme ceux d'une condition (`condition::reach`), et un maillon vide ou non résolu n'atteint rien ;
  - pour `inline`, les enfants de chaque objet atteint sont déroulés à leur place, récursivement, avec un ensemble des objets déjà déroulés pour cette ligne : un héritage cyclique s'arrête.

  Sans section, les enfants sont les références de contenance de la classe, comme `tree_children`.
- **Choisissable.** Une ligne est choisissable si la classe de son objet hérite d'une classe choisissable et que la condition de cette entrée est vraie. En réponse `Path`, chaque objet du chemin, sauf la racine, doit aussi avoir un identifiant. Une ligne choisissable n'est jamais la racine.
- **Libellés et icônes.** Ils sont préparés par classe dans le jeu du sélecteur (`ObjectNames`, qui réunit `ObjectLabels` et `ObjectIcons` et sert aussi au formulaire), une fois par sélecteur à l'ouverture de l'application, et de nouveau au changement de langue, comme ceux des vues. Seules les classes que son arbre peut montrer le sont, comme pour un arbre de la fenêtre : une clé manquante d'une classe jamais montrée n'est pas signalée. Ce sont celles de la source (pour `.`, les classes des objets qu'un formulaire montre avec un bouton vers le sélecteur, dans un champ ou une ligne de contenu ; pour `..`, celles qui peuvent les contenir ; pour un chemin, sa cible), puis celles qu'atteignent les enfants de l'arbre du jeu, sous-classes comprises ; un objet déroulé n'a pas de ligne, mais ses enfants en ont. Le parcours des classes atteintes (`tree::reachable_classes`) est celui d'un arbre de la fenêtre.
- **Sélection repliée.** Replier une ligne au-dessus de la sélection la reporte sur la ligne repliée, comme dans un arbre de la fenêtre : « Choisir » ne répond jamais par une ligne cachée.
- **Fermeture de la fenêtre.** Tant qu'une boîte de l'application est ouverte (celle des modifications non enregistrées, à une demande de fermeture), `AppState::chooser` ne donne pas la boîte de choix : elle ne se dessine jamais au-dessus, et revient si l'utilisateur annule la fermeture.
- **Lecture.** `ChooserRef` est le pendant de `TreeRef` pour l'interface. Il donne le titre, les lignes (retrait, triangle, icône, libellé, sélection), l'état de « Choisir » et les intentions.
- **Le document ne change pas** tant que la boîte est ouverte. Elle est modale : la présentation ne donne aucun raccourci, ni des vues (`AppState::shortcuts`) ni de la fenêtre (`AppState::window_shortcuts`), tant qu'une boîte est montrée, et ignore les intentions des vues. Les lignes ne dépendent donc pas de la révision.

### D138. Ouverture, valeur actuelle et réponse

- **Ouverture.** Une nouvelle intention de l'application, `Intent::OpenChooser { view, owner, feature }` (le propriétaire : l'objet montré ou une ligne, D124), construite au clic par `FormRef::chooser_intent`, demande à `AppState` d'ouvrir la boîte :
  1. la source est résolue : l'objet montré, son conteneur, ou un chemin depuis la racine ;
  2. la racine est dépliée ;
  3. la valeur actuelle est cherchée.

  Le bouton (`ChooserButton`, donné par `FormRef::chooser` pour un widget et `FormRef::link_chooser` pour la liste d'une référence, sans intention : seulement son état et sa propriété) est désactivé sans objet source, sans objet montré ou pour une source en lecture seule.
- **Champ non modifiable avec un sélecteur.** Un descripteur `editable: false` qui cite un sélecteur garde le bouton actif : le champ est désactivé, sa valeur ne se change que par la boîte. L'éditeur le déclare pour les chemins des conditions, après le test manuel : un chemin tapé à la main pouvait désigner une propriété qui n'existe pas. Le descripteur garde un seul sens (« pas de saisie »), et une source en lecture seule désactive toujours tout.
- **Valeur actuelle.** On la lit comme le champ la montre : le texte de la copie de travail ou du brouillon, y compris une saisie en cours, ou la cible de la copie.
  - En `Path`, chaque segment est cherché parmi les enfants de la ligne précédente, par l'identifiant de leur objet, le premier dans l'ordre ; chaque ligne trouvée est dépliée.
  - En `Objects`, la chaîne des conteneurs de la cible est remontée jusqu'à la source, puis redescendue en vérifiant que chaque objet est un enfant de la ligne précédente.
  - Si tout est trouvé, la dernière ligne est sélectionnée ; sinon, rien ne l'est.
- **Intentions de la boîte.** `Intent::Chooser(ChooserIntent)`, l'une de `Toggle { row }`, `Click { row }`, `DoubleClick { row }`, `Choose` et `Cancel`.
- **Réponse.** « Choisir » ferme la boîte, puis construit les intentions du champ, et `AppState` les applique comme si elles venaient de l'interface :
  - en `Path`, `FormIntent::Chosen` avec le texte : écrit comme la valeur d'une liste (`Set`), il passe aussi dans un champ non modifiable dont le descripteur cite un sélecteur, et dans lui seul ;
  - en `Objects`, le choix de la cible de la liste (`link_intent` avec `LinkTarget::Object`).

  Une valeur égale à l'actuelle ne modifie rien. C'est déjà le comportement de la copie de travail, et un brouillon fait pour rien est abandonné (D121). La réponse interne (`Answer`) est un texte ou un objet ; le mode multiple en fera une liste, le jour où il écrira une liste de liens.
- **Alternative écartée : écrire directement dans la copie de travail.** Ce serait un second chemin d'écriture, avec ses cas (brouillon, saisie en cours) à garder cohérents avec ceux des intentions. `Chosen` suit le chemin de `Set`, et ne diffère que par le contrôle du champ.

### D139. Dessin (`ortelia-ui-egui`)

- **Bouton d'un champ.** `draw_cell` dessine, après le widget d'un champ ou la liste d'une référence et sur la même ligne (`Drawer::with_chooser`), un bouton `…` (`ui.add_enabled`), nommé `Choisir…` par `accessible_name` et en infobulle, quand `FormRef::chooser` ou `FormRef::link_chooser` en donne un. Dans la grille, le widget laisse au bouton la place de sa largeur. Dans une ligne de contenu, la largeur du champ (`row_field_width`) compte le bouton.
- **Boîte.** Un module `chooser` dessine un `egui::Modal` (egui 0.37, API vérifiée dans Context7 : `Modal::new(id).show(ctx, ..)` rend une `ModalResponse` dont `should_close()` signale Échap ou un clic hors de la boîte). On y trouve :
  - le titre ;
  - les lignes dans une zone de défilement, par un `TableBuilder` d'une colonne comme l'arbre, dans un nœud de rôle `Tree` (le `Modal` est un nœud de rôle `Dialog`, où les tests cherchent l'arbre de la boîte, l'arbre de la fenêtre montrant les mêmes libellés) ; la première fois qu'une ouverture est dessinée (numéro d'ouverture de `ChooserRef::opening`), la table défile jusqu'à la ligne sélectionnée (`ChooserRef::selected_row`, `scroll_to_row`), egui gardant le décalage de l'ouverture précédente sous le même identifiant ; le changement du numéro se lit par `rows::counter_changed`, comme le compteur des déplacements d'une table ou d'un arbre ;
  - les boutons « Choisir » (grisé selon `ChooserRef`) et « Annuler ».

  `should_close()` émet `Cancel`. Un double-clic émet `DoubleClick`, et la présentation décide s'il choisit ou déplie.
- **Dessin partagé.** Le dessin d'une ligne (retrait, triangle nommé, icône, libellé) devient une fonction qui prend une description de ligne (`NodeView` : profondeur, dépliable, dépliée, icône, marque, libellé), que `TreeRef` et `ChooserRef` savent donner. L'arbre de la fenêtre garde ses canaux, son focus et son menu, et la boîte n'en a pas.
- **Tests.** Les tests egui_kittest vérifient :
  - le bouton d'un champ et d'une ligne, son nom et son intention ;
  - les lignes de la boîte ;
  - les intentions de la boîte (triangle, clic, double-clic, Choisir, Annuler, Échap).

  Une capture, `model_editor_chooser`, montre la boîte ouverte.

### D140. Textes d'Ortelia

Trois messages Fluent s'ajoutent dans `ui.ftl` (français et anglais), dans l'enum `Message` et ses exemples : `chooser-choose` (« Choisir »), `chooser-cancel` (« Annuler ») et `chooser-open` (« Choisir… », nom du bouton d'un champ). Ils sont transmis à l'interface par `UiTexts`. Le titre de la boîte est le libellé du champ, déjà traduit. L'erreur `ConfigError::WindowTreeChild` et les erreurs des jeux et des sélecteurs ont leurs messages dans `config.ftl` et leurs exemples dans `message::samples()` de `ortelia-config`.

### D141. Éditeur de modèles

- **Jeux** :
  - `choix-propriete` : `Class` a pour enfants `{ "path": "superClass", "inline": true }`, `attributes` et `references` ; `Reference` a `{ "path": "type", "inline": true, "when": <simple> }`, où `<simple>` vaut `Or(Not(IsSet upperBound), Compare upperBound EQ 1)` ;
  - `choix-propriete-directe` étend le précédent : `Reference` a `"children": []` ;
  - `choix-classe` : `Model` a pour enfants `packages`, `Package` a `packages` puis `classes`, et `Class` n'a pas d'enfant.
- **Sélecteurs** (source `..`, sauf `classe`) :
  - `chemin-attribut` (`Attribute`) ;
  - `chemin-attribut-ou-reference` (`Attribute`, `Reference` quand `containment` vaut `false`) ;
  - `chemin-reference-simple` (`Reference` quand `<simple>`) ;
  - `attribut-direct` et `reference-directe`, du jeu `choix-propriete-directe` ;
  - `classe` (source `/model`, jeu `choix-classe`, `Class`, réponse `Objects`).
- **Descripteurs** :
  - `Compare.path`, `CompareAttributes.path` et `other`, `IsSet.path`, `InstanceOf.path`, `Unique.path` et `Cycle.path`, chacun avec son sélecteur et `editable: false` : un chemin se choisit, il ne se saisit pas ;
  - `InstanceOf.class`, `Reference.type` et `Class.superClass`, avec `classe`.
- **Ordre des propriétés.** Les propriétés héritées viennent en tête, comme dans un formulaire déduit : l'enfant `superClass` déroulé est déclaré le premier.
- **Identifiant d'une propriété.** Le métamodèle déclare `Feature.name` identifiant : une réponse `Path` est faite des identifiants des lignes, et un attribut ou une référence doit en avoir un pour être choisi.

### D142. Format 0.21

`APP_FORMAT_VERSION` passe à `0.21`. La clé `reference` d'un enfant d'arbre devient `path`, et `deny_unknown_fields` refuse l'ancienne avec une erreur qui la cite. `examples/annuaire/app.json` et `examples/model-editor/app.json` sont réécrits. `cargo xtask gen-schemas` régénère `schemas/app.schema.json`. `gen-data` recopie l'`app.json` de l'annuaire : rien à changer dans le générateur.

## Risks / Trade-offs

- **[Libellés d'une boîte dans un autre jeu que la vue qui l'ouvre]** Le jeu d'un sélecteur est fixé par son nom (décision de l'exploration) : une boîte ouverte depuis une vue d'un jeu « compact » montre les libellés de son propre jeu. → C'est voulu pour cet incrément. Un parent relatif à la vue appelante pourra venir par une valeur réservée de `extends`.
- **[Exigence trop longue]** L'exigence « Présentations vérifiées contre le modèle » de `app-config` dépassait déjà 500 caractères dans la spécification principale. Elle est modifiée en entier, et `openspec validate --strict` la signale. → À scinder dans un changement dédié, si l'on veut que la validation stricte passe.
- **[Valeur actuelle introuvable]** Un chemin qui passe par une propriété renommée, ou une cible hors de l'arbre par ses conteneurs, ne sélectionne rien. → Les lignes trouvées restent dépliées, et la saisie libre reste possible.
- **[Grand modèle]** La boîte ne calcule que les lignes dépliées, et la recherche de la valeur actuelle ne suit que son chemin. Une classe à des centaines de propriétés reste rapide. → Un champ de recherche viendra si un modèle réel le demande.
- **[Deux façons de choisir une cible]** Pour `superClass`, `type` et `InstanceOf.class`, la liste et la boîte coexistent. → Les deux donnent la même intention : rien ne peut diverger.
- **[Ligne sans identifiant en réponse `Path`]** Une telle ligne n'est pas choisissable, ni aucune ligne sous elle. → Dans l'éditeur, toute propriété a un nom, qui est son identifiant : le métamodèle déclare `Feature.name` identifiant (`"identifier": true`). Aucune référence non contenante ne désigne une propriété : deux propriétés de même nom dans deux classes ne sont pas un identifiant en double.

## Migration Plan

`app.json` 0.20 est refusé (**BREAKING**) : il faut passer `formatVersion` à `0.21` et renommer `reference` en `path` dans les enfants d'arbre. Il n'y a pas de migration automatique, comme pour les versions précédentes. Les deux exemples du dépôt sont réécrits dans le changement.

## Open Questions

- La largeur et la hauteur de la boîte (taille fixe, ou retenue dans l'état de session) se régleront au test manuel, sans changer les spécifications.
