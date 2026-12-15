## ADDED Requirements

### Requirement: Éditeur d'essai
Les tests des actions de source SHALL disposer d'une application d'essai, l'éditeur d'essai, écrit dans un dossier temporaire par une aide des tests (`ortelia_service::test_apps::copy_test_editor`, derrière la feature `test-support`) à partir des fichiers inclus de l'application de design (son `app.json`, `editor.model.json`, `base-types.json`, ses icônes), à côté d'une copie du modèle de l'annuaire, qui a les mêmes sources, vues et présentations que l'éditeur de modèles, et dont la barre de menus déclare le menu « Fichier » avec Nouveau modèle (Ctrl+N), Ouvrir un modèle… (Ctrl+O), Recharger le modèle, un séparateur, Enregistrer (`SaveAll`, Ctrl+S), Enregistrer sous… (Ctrl+Maj+S), un séparateur et Quitter (`Quit`), puis le menu « Affichage », avec le sous-menu « Langue ». Nouveau modèle, Ouvrir un modèle…, Recharger le modèle et Enregistrer sous… SHALL être des actions de source qui nomment la source `modele` (`NewSource`, `OpenSource`, `ReloadSource`, `SaveSourceAs`). Un test l'ouvre sur une copie du modèle de l'annuaire ; ce n'est pas un exemple, et Ortelia ne l'inclut pas.

#### Scenario: Ouverture de l'éditeur d'essai
- **WHEN** un test ouvre l'éditeur d'essai sur une copie de `annuaire.model.json`, sans état de session
- **THEN** il s'ouvre sans erreur, sans avertissement ni problème de validation, et le menu `Fichier` a les entrées `Nouveau modèle`, `Ouvrir un modèle…`, `Recharger le modèle`, un séparateur, `Enregistrer`, `Enregistrer sous…`, un séparateur, puis `Quitter`

#### Scenario: Modèle neuf enregistré sous un autre nom
- **WHEN** dans l'éditeur d'essai, on choisit Nouveau modèle, crée un package `essai` puis une classe `Chose` concrète, nomme les deux, puis Enregistrer sous… dans un dossier temporaire
- **THEN** le fichier écrit se compile comme modèle, avec le format `0.8`, le package `essai` et la classe `Chose`

## MODIFIED Requirements

### Requirement: Disposition de l'éditeur
La fenêtre de l'éditeur SHALL être partagée en deux, de haut en bas. En haut, la vue arbre `arbre`, à gauche, part de la racine avec trois niveaux dépliés ; la vue formulaire `proprietes`, à droite, n'a pas de classe déclarée. En bas, la vue table `problemes` montre le document des problèmes. L'arbre et la table des problèmes envoient sur le canal `selection`, que l'arbre et le formulaire reçoivent. L'arbre suit la sélection, actif à l'ouverture.

#### Scenario: Deux vues
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** la fenêtre montre en haut la vue arbre `arbre` à gauche et la vue formulaire `proprietes` à droite, sans objet montré

#### Scenario: Table des problèmes en bas
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** la vue table `problemes` occupe le bas de la fenêtre, sous l'arbre et le formulaire, sans ligne

#### Scenario: Suivi actif à l'ouverture
- **WHEN** on ouvre l'éditeur de modèles, sans état de session
- **THEN** le bouton de suivi de l'arbre est actif

### Requirement: Arbre du modèle édité
Chaque nœud de l'arbre de l'éditeur SHALL dire le genre de son objet par son libellé : l'espace de travail `Espace de travail`, le modèle `Modèle`, le groupe des types de base `Types de base`, un type de base `Type de base : <nom>`, un package `Package : <nom>`, une classe `Classe : <nom>`, un énuméré `Énuméré : <nom>`, un type de donnée `Type de donnée : <nom>`, un import `Import : <modèle>`, un attribut `Attribut <nom> : <type>`, une référence `Référence <nom> : <type>`, une contrainte `Contrainte : <nom>`, un littéral par son nom. Sous l'espace de travail, l'arbre montre le modèle, puis les types de base. Sous le modèle, l'arbre montre ses imports, puis ses packages.

#### Scenario: Deux premiers niveaux
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** sous `Modèle`, l'arbre montre `Package : annuaire`, puis sous lui `Classe : Racine`, `Classe : Annuaire`, `Classe : Personne`, `Énuméré : SituationFamiliale` et `Type de donnée : TexteLong`, repliés

#### Scenario: Espace de travail et types de base
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** l'arbre montre, dans l'ordre : `Espace de travail`, `Modèle` et sa branche, puis `Types de base` et ses six types de base

#### Scenario: Attributs et références
- **WHEN** on déplie `Classe : Personne` et `Classe : Annuaire`
- **THEN** sous `Classe : Personne`, le premier enfant est `Attribut nom : String`, et sous `Classe : Annuaire`, l'unique enfant est `Référence personnes : Personne`

#### Scenario: Libellés en anglais
- **WHEN** la langue courante passe à `en`
- **THEN** le premier nœud est `Workspace`, le nœud du package est `Package: annuaire`, celui de la classe `Personne` est `Class: Personne`, et celui du type `String` est `Base type: String`

### Requirement: Icônes de l'arbre de l'éditeur
Chaque nœud de l'arbre de l'éditeur SHALL montrer une icône selon le genre de son objet : `espace` pour l'espace de travail, `modele` pour le modèle, `import` pour un import, `types-de-base` pour le groupe des types de base, `type-de-base` pour un type de base, `package` pour un package, `classe` pour une classe concrète et `classe-abstraite` pour une classe abstraite, `enumere` pour un énuméré, `type-de-donnee` pour un type de donnée, `attribut` pour un attribut, `reference` pour une référence, `contrainte` pour une contrainte, `litteral` pour un littéral. Un attribut ou une référence SHALL porter en bas à droite une décoration selon ses bornes, une au plus : aucune pour `0..1` (bornes absentes), `un` (un trait) pour `1`, `multiple` (une `*`) pour `0..*`, `un-ou-plus` (un `+`) pour `1..*`, et `intervalle` (deux points joints par un tiret) pour toutes les autres bornes (`n..m` : borne inférieure de 2 ou plus, ou borne supérieure finie au-delà de 1). Une borne absente vaut sa valeur par défaut (0 pour l'inférieure, 1 pour la supérieure). Les icônes sont des fichiers SVG de `ortelia:design/icons/`, dessinés pour Ortelia.

#### Scenario: Genres distingués
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** les lignes `Espace de travail`, `Modèle`, `Package : annuaire`, `Classe : Personne`, `Énuméré : SituationFamiliale`, `Type de donnée : TexteLong`, `Types de base` et `Type de base : String` ont les icônes `espace`, `modele`, `package`, `classe`, `enumere`, `type-de-donnee`, `types-de-base` et `type-de-base`

#### Scenario: Référence multiple et attributs simples
- **WHEN** on déplie `Classe : Annuaire` et `Classe : Personne`
- **THEN** la ligne `Référence personnes : Personne` a l'icône `reference` décorée de `multiple`, la ligne `Attribut nom : String` (obligatoire) l'icône `attribut` décorée de `un`, et la ligne `Attribut prenom : String` l'icône `attribut` sans décoration

#### Scenario: Cardinalités
- **WHEN** on sélectionne `Attribut prenom : String`, puis on applique successivement la borne inférieure `1`, la borne supérieure `*`, la borne inférieure `0`, la borne supérieure `3` et la borne supérieure `1`
- **THEN** la ligne `Attribut prenom : String` est décorée successivement de `un`, `un-ou-plus`, `multiple`, `intervalle`, puis d'aucune décoration, et jamais de deux à la fois

#### Scenario: Classe rendue abstraite
- **WHEN** on sélectionne `Classe : Personne`, coche `Abstraite` puis applique
- **THEN** la ligne `Classe : Personne` a l'icône `classe-abstraite`

#### Scenario: Littéral
- **WHEN** on déplie `Énuméré : SituationFamiliale`
- **THEN** la ligne `CELIBATAIRE` a l'icône `litteral`

### Requirement: Types de base de l'éditeur
L'éditeur SHALL fournir les types de base `String`, `Int`, `Float`, `Boolean`, `Date` et `DateTime` comme des objets de la classe `BaseType` du métamodèle, dans cet ordre, lus de `ortelia:design/base-types.json` par la source en lecture seule `types-de-base`. Le type d'un attribut désigne ainsi un type de base, un type de donnée ou un énuméré du modèle ; le type de base d'un type de donnée, un type de base seulement.

#### Scenario: Types de base dans l'arbre
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** sous le nœud `Types de base`, l'arbre montre `Type de base : String`, `Type de base : Int`, `Type de base : Float`, `Type de base : Boolean`, `Type de base : Date` et `Type de base : DateTime`, chacun avec l'icône `type-de-base`

#### Scenario: Type d'un attribut
- **WHEN** on ouvre l'éditeur de modèles, et que l'on lit la référence `type` de l'attribut `taille` de `Personne`
- **THEN** elle désigne le type de base `Float`

#### Scenario: Type de base d'un type de donnée écrit à la main
- **WHEN** on ouvre une copie de `examples` où le type de donnée `TexteLong` de `annuaire.model.json` a pour type de base l'énuméré `SituationFamiliale`
- **THEN** l'éditeur s'ouvre, et la validation donne un problème de référence non résolue sur la référence `baseType` de `TexteLong`

### Requirement: Références choisies dans l'éditeur
Dans l'éditeur, la super-classe d'une classe, le type d'un attribut, le type d'une référence et le type de base d'un type de donnée SHALL se choisir dans une liste, sans changer `ortelia:design/app.json`, et le choix appliqué SHALL être écrit dans le fichier de modèle enregistré. La liste du type de base d'un type de donnée SHALL ne proposer que les types de base.

#### Scenario: Type d'un attribut enregistré
- **WHEN** sur une copie de `examples` dans un dossier temporaire, on sélectionne l'attribut `taille` de `Personne`, choisit `Type de base : Int` dans la liste `Type`, applique, puis enregistre
- **THEN** dans le fichier de modèle enregistré, l'attribut `taille` a `"type": "Int"`, `base-types.json` est inchangé, et le fichier se compile comme un modèle

#### Scenario: Type de base d'un type de donnée
- **WHEN** on sélectionne `Type de donnée : TexteLong`, et que l'on ouvre la liste `Type de base`
- **THEN** elle montre `Type de base : String`, et propose sans entrée vide les six types de base seulement, de `Type de base : String` à `Type de base : DateTime`, sans énuméré ni type de donnée

### Requirement: Suppression d'un objet utilisé dans l'éditeur
Dans l'éditeur, supprimer un objet désigné par d'autres (une classe, un énuméré, un type de donnée) SHALL ouvrir une boîte qui nomme les références qui le désignent et laisse le choix entre les vider, les garder non résolues avec leur identifiant, ou annuler, sans changer `ortelia:design/app.json`. Le choix appliqué SHALL être écrit dans le fichier de modèle enregistré.

#### Scenario: Classe `Personne` supprimée en vidant les références
- **WHEN** sur une copie de `examples` dans un dossier temporaire, on sélectionne `Classe : Personne` dans l'arbre, déclenche l'action de suppression, choisit `Supprimer et vider les références`, puis enregistre
- **THEN** le nœud de la référence d'`Annuaire` n'a plus de type dans son libellé, et dans le fichier de modèle enregistré, la classe `Personne` est absente et la référence `personnes` d'`Annuaire` n'a pas de clé `type`

#### Scenario: Énuméré supprimé en gardant les identifiants
- **WHEN** sur une copie de `examples`, on supprime l'énuméré `SituationFamiliale` en choisissant `Supprimer et garder les identifiants`, puis enregistre
- **THEN** dans le fichier de modèle enregistré, l'énuméré est absent et l'attribut `situation` de `Personne` a toujours `"type": "SituationFamiliale"`

### Requirement: Jeux de choix de l'éditeur
`ortelia:design/app.json` SHALL déclarer trois jeux pour ses boîtes de choix :
- `choix-propriete` : une classe montre les propriétés de sa super-classe, déroulées en ligne, puis ses attributs et ses références ; une référence simple, les propriétés de sa classe cible, déroulées en ligne ;
- `choix-propriete-directe`, dérivé du précédent : une référence n'a pas d'enfant ;
- `choix-classe` : le modèle montre ses packages, un package ses packages puis ses classes, une classe rien.

#### Scenario: Propriétés d'un type de donnée
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, et qu'une boîte du jeu `choix-propriete` montre la classe `DataType`
- **THEN** les enfants de sa racine sont `name`, `pattern`, `min`, `max`, `minLength`, `maxLength` et `baseType`, et la ligne `baseType` a pour seul enfant `name`

#### Scenario: Arbre de la fenêtre inchangé
- **WHEN** l'éditeur est ouvert, et que l'on déplie la classe `Personne` dans l'arbre de la fenêtre
- **THEN** ses enfants sont ses attributs, sans propriété héritée ni propriété d'une classe cible

### Requirement: Modèles des exemples sans erreur de compilation
Ouvert sur chacun des fichiers de modèle des exemples (`annuaire.model.json`, `reseau.model.json`, `metamodel.model.json`), l'éditeur SHALL n'en signaler aucune erreur de compilation : le modèle édité est compilé et ne donne aucun problème de compilation.

#### Scenario: Annuaire
- **WHEN** on ouvre l'éditeur de modèles, sans état de session
- **THEN** le modèle édité est compilé, et la barre d'état n'indique aucune erreur

#### Scenario: Réseau météo et métamodèle
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `../reseau-meteo/reseau.model.json`, puis sur une autre dont elle lit `metamodel.model.json`
- **THEN** dans chacune, l'analyse ne rend aucune erreur de compilation

### Requirement: Modèles importés dans l'éditeur
`editor.model.json` SHALL déclarer la classe `ImportedModels`, de liste de contenance `models` de `Model`, et la référence de contenance obligatoire `imported` de `Workspace`, de type `ImportedModels`. L'arbre de l'éditeur SHALL montrer le nœud `Modèles importés` (`Imported models` en anglais), avec son icône, après les types de base, déplié à l'ouverture comme eux, et sous lui un modèle par fichier importé, déplié à l'ouverture comme le modèle édité, ses packages repliés. Ouvert sur `editor.model.json`, l'éditeur SHALL n'avoir aucune référence non résolue, aucune erreur de compilation, et proposer les classes du métamodèle dans les listes de types.

#### Scenario: Éditeur ouvert sur son propre modèle
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `editor.model.json`
- **THEN** il n'y a aucune référence non résolue, aucune erreur de compilation, et l'arbre montre, sous `Modèles importés`, la ligne `Modèle (ortelia:metamodel)`, dépliée, puis la ligne repliée `Package : ortelia`

#### Scenario: Nœud vide
- **WHEN** on ouvre l'éditeur de modèles, dont le modèle édité n'a pas d'import
- **THEN** l'arbre montre le nœud `Modèles importés`, sans enfant, après `Types de base`

### Requirement: Application de l'éditeur de modèles
L'éditeur de modèles SHALL être l'application de design incluse dans Ortelia (`ortelia:design/app.json`, voir `design-mode`) : son modèle racine est `ortelia:design/editor.model.json`, qui déclare les classes de l'éditeur et importe le métamodèle intégré (`ortelia:metamodel`), de racine `Workspace`, avec trois sources : `modele`, au format `json`, sans fichier, qui lit dans la branche `/model` le fichier de modèle qu'on lui donne à l'ouverture ; `types-de-base`, au format `json`, en lecture seule, qui lit `base-types.json` dans la branche `/baseTypes/types` ; et `modeles-importes`, source `ModelImports` qui suit `modele` et remplit la branche `/imported/models`. Dans les spécifications, « ouvrir l'éditeur de modèles » veut dire ouvrir l'application de design sur le modèle de `examples/annuaire/app.json` (`annuaire.model.json`), sauf quand un autre modèle est nommé. Ouverte sans état de session, elle SHALL s'ouvrir sans erreur, sans avertissement ni problème de validation, dans chacune de ses langues, `fr` et `en`.

#### Scenario: Ouverture en français
- **WHEN** on ouvre l'éditeur de modèles, sans état de session
- **THEN** l'application s'ouvre sans erreur, sans avertissement ni problème de validation, la langue courante est `fr`, et son titre est `Éditeur de modèles`

#### Scenario: Ouverture en anglais
- **WHEN** on ouvre l'éditeur de modèles, puis que la langue courante passe à `en`
- **THEN** il n'y a toujours aucun avertissement, et son titre est `Model editor`

#### Scenario: Métamodèle intégré cité
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** `model.file` vaut `editor.model.json`, ce fichier a pour seul import `ortelia:metamodel`, et la source `modele` n'a pas de fichier

### Requirement: Barre de menus de l'éditeur
L'éditeur de modèles SHALL déclarer sa barre de menus : le menu « Fichier », avec Recharger le modèle, un séparateur, Enregistrer (`SaveAll`, Ctrl+S), un séparateur et Quitter (`Quit`), puis le menu « Affichage », avec la case « Mode design » (`ToggleDesign`, Ctrl+Maj+D) et le sous-menu « Langue ». Ses textes SHALL être des libellés de son `app.json`, en français et en anglais, sauf ceux de `SaveAll`, `Quit` et `ToggleDesign`, textes d'Ortelia. Il ne propose ni Nouveau modèle, ni Ouvrir un modèle…, ni Enregistrer sous… : il édite le modèle de l'application ouverte.

#### Scenario: Barre en anglais
- **WHEN** l'éditeur de modèles est ouvert, puis passe à `en`
- **THEN** la présentation fournit les menus `File` puis `View` ; `File` a les entrées `Reload the model`, un séparateur, `Save`, un séparateur, puis `Quit` ; `View` a l'entrée `Design mode` puis le sous-menu `Language`

#### Scenario: Entrées actives à l'ouverture
- **WHEN** l'éditeur de modèles est ouvert en français, sans modification
- **THEN** dans le menu `Fichier`, `Enregistrer` est grisée, et `Recharger le modèle` et `Quitter` sont actives

## REMOVED Requirements

### Requirement: Actions de la source du modèle
**Reason**: L'éditeur de modèles, inclus dans Ortelia, édite le modèle de l'application ouverte : ouvrir un autre fichier, en créer un ou l'enregistrer sous un autre nom le détacherait de l'application.
**Migration**: Les actions de source restent offertes aux applications ; leurs tests passent par l'éditeur d'essai (exigence « Éditeur d'essai »). Recharger le modèle reste dans l'éditeur (`ReloadSource` de la source `modele`).

### Requirement: Modèle construit de zéro
**Reason**: Nouveau modèle et Enregistrer sous… quittent l'éditeur de modèles ; un modèle neuf s'écrit dans l'éditeur d'essai. Créer une application depuis un dossier vide vient avec le changement `nouvelle-application`.
**Migration**: Le scénario du modèle neuf passe à l'exigence « Éditeur d'essai » ; celui du modèle de l'annuaire réenregistré est couvert par « Modèle enregistré utilisable » et par l'enregistrement en mode design (`design-mode`).
