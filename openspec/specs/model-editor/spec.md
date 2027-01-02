# model-editor Specification

## Purpose

Décrire l'application de l'éditeur de modèles (`crates/ortelia-service/builtin/design`, incluse dans l'exécutable), construite sans code avec Ortelia : elle édite un fichier de modèle comme des données dont le modèle est le métamodèle, avec un arbre, un formulaire et des actions.

## Requirements

### Requirement: Application de l'éditeur de modèles
L'éditeur de modèles SHALL être l'application de design incluse dans Ortelia (`ortelia:design/app.json`, voir `design-mode`), de racine `Workspace`. Dans les spécifications, l'ouvrir veut dire l'ouvrir sur `test-data/annuaire/annuaire.model.json`, sans configuration, sauf quand un autre modèle est nommé. Ouverte sans état de session, elle SHALL s'ouvrir sans erreur, sans avertissement ni problème de validation, en `fr` et en `en`.

#### Scenario: Ouverture en français
- **WHEN** on ouvre l'éditeur de modèles, sans état de session
- **THEN** l'application s'ouvre sans erreur, sans avertissement ni problème de validation, la langue courante est `fr`, et son titre est `Éditeur de modèles`

#### Scenario: Ouverture en anglais
- **WHEN** on ouvre l'éditeur de modèles, puis que la langue courante passe à `en`
- **THEN** il n'y a toujours aucun avertissement, et son titre est `Model editor`

#### Scenario: Métamodèle intégré cité
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** `model.file` vaut `editor.model.json`, ce fichier a pour imports `ortelia:metamodel` et `ortelia:app`, et les sources `modele` et `application` n'ont pas de fichier

### Requirement: Disposition de l'éditeur
La fenêtre de l'éditeur SHALL être partagée en deux, de haut en bas. En haut, la vue arbre `arbre`, à gauche, part de la racine avec deux niveaux dépliés : les packages, les présentations et la fenêtre sont repliés ; la vue formulaire `proprietes`, à droite, n'a pas de classe déclarée. En bas, la vue table `problemes` montre le document des problèmes. L'arbre et la table des problèmes envoient sur le canal `selection`, que l'arbre et le formulaire reçoivent. L'arbre suit la sélection, actif à l'ouverture.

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
Chaque nœud de l'arbre de l'éditeur SHALL dire le genre de son objet par son libellé : l'espace de travail `Espace de travail`, le modèle `Modèle`, le groupe des types de base `Types de base`, un type de base `Type de base : <nom>`, un package `Package : <nom>`, une classe `Classe : <nom>` suivi de sa super-classe (voir « Super-classe dans le libellé d'une classe »), un énuméré `Énuméré : <nom>`, un type de donnée `Type de donnée : <nom>`, un import `Import : <modèle>`, un attribut `Attribut <nom> : <type>`, une référence `Référence <nom> : <type>`, une contrainte `Contrainte : <nom>`, un littéral par son nom. Sous l'espace de travail, l'arbre montre le modèle, puis les types de base. Sous le modèle, l'arbre montre ses imports, puis ses packages.

#### Scenario: Deux premiers niveaux
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** sous `Modèle`, l'arbre montre `Package : annuaire`, replié
- **THEN** une fois ce package déplié, il montre sous lui `Classe : Racine`, `Classe : Annuaire`, `Classe : Personne`, `Énuméré : SituationFamiliale` et `Type de donnée : TexteLong`, repliés

#### Scenario: Espace de travail et types de base
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** l'arbre montre, dans l'ordre : `Espace de travail`, `Modèle` et sa branche, puis `Types de base` et ses six types de base

#### Scenario: Attributs et références
- **WHEN** on déplie `Classe : Personne` et `Classe : Annuaire`
- **THEN** sous `Classe : Personne`, le premier enfant est `Attribut nom : String`, et sous `Classe : Annuaire`, l'unique enfant est `Référence personnes : Personne`

#### Scenario: Libellés en anglais
- **WHEN** la langue courante passe à `en`
- **THEN** le premier nœud est `Workspace`, le nœud du package est `Package: annuaire`, celui de la classe `Personne` est `Class: Personne`, et celui du type `String` est `Base type: String`

### Requirement: Formulaire de l'objet sélectionné
L'arbre SHALL envoyer sa sélection sur le canal `selection`, que le formulaire reçoit : le formulaire SHALL montrer l'objet sélectionné seul, dans le formulaire de sa classe réelle : celui que déclare la présentation de sa classe (type de donnée, contrainte), sinon le formulaire déduit de sa classe. Les champs des références non contenantes (super-classe, type, type de base) sont des listes des cibles possibles (voir `form-editing`).

#### Scenario: Classe sélectionnée
- **WHEN** on clique sur le nœud `Classe : Personne`
- **THEN** le formulaire montre les champs `Nom`, `Abstraite`, `Noms qualifiés` et `Super-classe`, le champ `Nom` vaut `Personne`, et la liste `Super-classe`, active, est vide

#### Scenario: Référence sélectionnée
- **WHEN** on clique sur le nœud `Référence personnes : Personne`
- **THEN** le formulaire montre les champs de `Feature` puis ceux de `Reference` : `Nom` vaut `personnes`, `Borne supérieure` vaut `*`, la liste `Type`, active, montre `Classe : Personne`, et la case `Ordonnée`, sans valeur dans le fichier, est indéterminée

### Requirement: Version du format non modifiable
Le champ de la version du format d'un modèle (`Model.formatVersion`) SHALL être non modifiable dans l'éditeur (voir `form-editing`).

#### Scenario: Racine sélectionnée
- **WHEN** on clique sur le nœud `Modèle`
- **THEN** le champ `Version du format` vaut `0.3` et il est désactivé, alors que le formulaire montre un objet

### Requirement: Borne supérieure illimitée
Dans l'éditeur, une borne supérieure (`Feature.upperBound`) de valeur -1 SHALL être montrée `*`, et la saisie de `*` dans son champ SHALL donner -1 (voir `class-presentations`).

#### Scenario: Attribut rendu multiple
- **WHEN** sur une copie de `test-data` dans un dossier temporaire, on sélectionne `Attribut prenom : String`, saisit `*` dans le champ `Borne supérieure`, quitte le champ, applique, puis enregistre
- **THEN** le champ affiche `*`, et dans le fichier de modèle enregistré, l'attribut `prenom` a `"upperBound": -1`

### Requirement: Créer et supprimer dans l'arbre
Le menu contextuel de l'arbre SHALL proposer, pour l'objet sélectionné seul, directement et sans sous-menu, les créations que sa classe permet, puis, après un séparateur, la suppression : sous le modèle, un import, un package, un package depuis un fichier (voir `model-from-file`) ; sous un package, un package, une classe, un énuméré, un type de donnée ; sous une classe, un attribut, une référence, une contrainte ; sous un énuméré, un littéral. L'espace de travail, le modèle, le groupe des types de base et les types de base MUST NOT être supprimables, et aucune création n'est proposée sous l'espace de travail, le groupe des types de base ou un type de base.

#### Scenario: Menu d'une classe
- **WHEN** on fait un clic droit sur le nœud `Classe : Personne`
- **THEN** le menu propose `Nouvel attribut`, `Nouvelle référence` et `Nouvelle contrainte`, puis un séparateur, puis `Supprimer`

#### Scenario: Menu de la racine
- **WHEN** on fait un clic droit sur le nœud `Espace de travail`
- **THEN** aucun menu ne s'ouvre

#### Scenario: Menu du modèle
- **WHEN** on fait un clic droit sur le nœud `Modèle`
- **THEN** le menu ne propose que les entrées `Nouvel import`, `Nouveau package` puis `Nouveau package depuis un fichier JSON ou JSON Schema…`

#### Scenario: Pas de menu sur un type de base
- **WHEN** on fait un clic droit sur le nœud `Type de base : String`
- **THEN** aucun menu ne s'ouvre

### Requirement: Modèle enregistré utilisable
Un modèle modifié dans l'éditeur puis enregistré SHALL rester un fichier de modèle valide, que le système relit et compile comme un modèle.

#### Scenario: Attribut renommé
- **WHEN** sur une copie de `test-data` dans un dossier temporaire, on renomme l'attribut `notes` de `Personne` en `remarques`, applique, puis enregistre
- **THEN** le fichier de modèle enregistré se compile comme un modèle, et la classe `Personne` y a un attribut `remarques` et plus d'attribut `notes`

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

### Requirement: Bandeau de l'éditeur
Le formulaire de l'éditeur SHALL montrer dans son bandeau l'icône et le libellé de l'objet sélectionné.

#### Scenario: Référence sélectionnée
- **WHEN** on clique sur le nœud `Référence personnes : Personne`
- **THEN** le bandeau du formulaire a l'icône `reference` décorée de `multiple`, et le libellé `Référence personnes : Personne`

### Requirement: Types de base de l'éditeur
L'éditeur SHALL fournir les types de base `String`, `Int`, `Float`, `Boolean`, `Date` et `DateTime` comme des objets de la classe `BaseType` du métamodèle, dans cet ordre, lus de `ortelia:design/base-types.json` par la source en lecture seule `types-de-base`. Le type d'un attribut désigne ainsi un type de base, un type de donnée ou un énuméré du modèle ; le type de base d'un type de donnée, un type de base seulement.

#### Scenario: Types de base dans l'arbre
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** sous le nœud `Types de base`, l'arbre montre `Type de base : String`, `Type de base : Int`, `Type de base : Float`, `Type de base : Boolean`, `Type de base : Date` et `Type de base : DateTime`, chacun avec l'icône `type-de-base`

#### Scenario: Type d'un attribut
- **WHEN** on ouvre l'éditeur de modèles, et que l'on lit la référence `type` de l'attribut `taille` de `Personne`
- **THEN** elle désigne le type de base `Float`

#### Scenario: Type de base d'un type de donnée écrit à la main
- **WHEN** on ouvre une copie de `test-data` où le type de donnée `TexteLong` de `annuaire.model.json` a pour type de base l'énuméré `SituationFamiliale`
- **THEN** l'éditeur s'ouvre, et la validation donne un problème de référence non résolue sur la référence `baseType` de `TexteLong`

### Requirement: Renommage suivi à l'enregistrement
Renommer dans l'éditeur un objet désigné par d'autres (une classe, un type de donnée, un énuméré) SHALL mettre à jour, dans les libellés et dans le fichier enregistré, toutes les références qui le désignent.

#### Scenario: Classe `Personne` renommée
- **WHEN** sur une copie de `test-data` dans un dossier temporaire, on sélectionne `Classe : Personne`, remplace son nom par `Individu`, applique, puis enregistre
- **THEN** le nœud de la référence d'`Annuaire` devient `Référence personnes : Individu`, et dans le fichier de modèle enregistré, la référence `personnes` d'`Annuaire` a `"type": "Individu"` ; le fichier se compile comme un modèle

#### Scenario: Énuméré renommé
- **WHEN** sur une copie de `test-data`, on renomme l'énuméré `SituationFamiliale` en `Situation`, applique, puis enregistre
- **THEN** dans le fichier de modèle enregistré, l'attribut `situation` de `Personne` a `"type": "Situation"`

### Requirement: Références choisies dans l'éditeur
Dans l'éditeur, la super-classe d'une classe, le type d'un attribut, le type d'une référence et le type de base d'un type de donnée SHALL se choisir dans une liste, sans changer `ortelia:design/app.json`, et le choix appliqué SHALL être écrit dans le fichier de modèle enregistré. La liste du type de base d'un type de donnée SHALL ne proposer que les types de base.

#### Scenario: Type d'un attribut enregistré
- **WHEN** sur une copie de `test-data` dans un dossier temporaire, on sélectionne l'attribut `taille` de `Personne`, choisit `Type de base : Int` dans la liste `Type`, applique, puis enregistre
- **THEN** dans le fichier de modèle enregistré, l'attribut `taille` a `"type": "Int"`, `base-types.json` est inchangé, et le fichier se compile comme un modèle

#### Scenario: Type de base d'un type de donnée
- **WHEN** on sélectionne `Type de donnée : TexteLong`, et que l'on ouvre la liste `Type de base`
- **THEN** elle montre `Type de base : String`, et propose sans entrée vide les six types de base seulement, de `Type de base : String` à `Type de base : DateTime`, sans énuméré ni type de donnée

### Requirement: Suppression d'un objet utilisé dans l'éditeur
Dans l'éditeur, supprimer un objet désigné par d'autres (une classe, un énuméré, un type de donnée) SHALL ouvrir une boîte qui nomme les références qui le désignent et laisse le choix entre les vider, les garder non résolues avec leur identifiant, ou annuler, sans changer `ortelia:design/app.json`. Le choix appliqué SHALL être écrit dans le fichier de modèle enregistré.

#### Scenario: Classe `Personne` supprimée en vidant les références
- **WHEN** sur une copie de `test-data` dans un dossier temporaire, on sélectionne `Classe : Personne` dans l'arbre, déclenche l'action de suppression, choisit `Supprimer et vider les références`, puis enregistre
- **THEN** le nœud de la référence d'`Annuaire` n'a plus de type dans son libellé, et dans le fichier de modèle enregistré, la classe `Personne` est absente et la référence `personnes` d'`Annuaire` n'a pas de clé `type`

#### Scenario: Énuméré supprimé en gardant les identifiants
- **WHEN** sur une copie de `test-data`, on supprime l'énuméré `SituationFamiliale` en choisissant `Supprimer et garder les identifiants`, puis enregistre
- **THEN** dans le fichier de modèle enregistré, l'énuméré est absent et l'attribut `situation` de `Personne` a toujours `"type": "SituationFamiliale"`

### Requirement: Validation dans l'éditeur
Dans l'éditeur de modèles, un nom qui ne respecte pas le motif `Identifier`, une référence obligatoire vidée par une suppression, et chaque contrainte du métamodèle non respectée (classe super-classe d'elle-même, borne inférieure supérieure à la borne supérieure, nom de package en double, identifiant facultatif) SHALL être signalés sur l'objet fautif, avec leur sévérité : dans le bandeau, sur le champ, et dans l'arbre jusqu'à la racine.

#### Scenario: Nom invalide
- **WHEN** dans l'éditeur, on renomme l'attribut `prenom` de `Personne` en `pré nom` et applique
- **THEN** l'attribut a un problème de motif sur `name`, son champ `name` le donne, son bandeau donne 1 problème, et les lignes de l'attribut, de la classe `Personne`, du package, du modèle et de l'espace de travail ont la marque d'erreur

#### Scenario: Référence obligatoire vidée par une suppression
- **WHEN** dans l'éditeur, on supprime la classe `Personne` en vidant les références, puis on sélectionne la référence `personnes` d'`Annuaire`
- **THEN** le champ `type` de la référence donne un problème de valeur obligatoire, et la barre d'état indique au moins une erreur de validation

#### Scenario: Classe créée sans nom
- **WHEN** dans l'éditeur, on crée une classe dans le package `annuaire`
- **THEN** la classe créée a un problème de valeur obligatoire sur `name`

#### Scenario: Classe super-classe d'elle-même
- **WHEN** dans l'éditeur, on choisit `Personne` comme super-classe de la classe `Personne` et applique
- **THEN** la classe a un problème `ERROR` de la contrainte `cycleHeritage` sur `superClass`, son champ `Super-classe` le donne avec le message `Une classe ne peut pas hériter d'elle-même.`, son bandeau donne 1 erreur, et les lignes de la classe, du package, du modèle et de l'espace de travail ont la marque d'erreur

#### Scenario: Borne inférieure supérieure à la borne supérieure
- **WHEN** dans l'éditeur, on donne à la référence `personnes` d'`Annuaire` la borne inférieure 3 et la borne supérieure 2, et applique
- **THEN** la référence a un problème `ERROR` de la contrainte `bornes` sur `lowerBound`, que son champ `Borne inférieure` donne, et la ligne de la référence a la marque d'erreur

#### Scenario: Deux classes de même nom
- **WHEN** dans l'éditeur, on renomme la classe `Annuaire` en `Personne` et applique
- **THEN** les deux classes `Personne` ont chacune un seul problème, l'identifiant en double, sur `name`

#### Scenario: Identifiant facultatif
- **WHEN** dans l'éditeur, on coche `Identifiant` de l'attribut `prenom` de `Personne` et applique
- **THEN** l'attribut a un problème `WARNING` de la contrainte `identifiantObligatoire`, et la barre d'état indique `⚠ 1 avertissement`

### Requirement: Contraintes et conditions dans l'éditeur
Dans l'arbre de l'éditeur, une contrainte SHALL n'avoir aucun enfant. La présentation de `Constraint` SHALL déclarer son formulaire : `Nom`, `Sévérité` et `Message`, puis `Condition`, qui montre la condition en lignes (voir `form-contents`), où elle se crée, se modifie et se retire. Chaque classe de condition SHALL garder son libellé de classe, nom de la classe dans les lignes, et le libellé par genre de ses objets, que montrent les boîtes.

#### Scenario: Contrainte du métamodèle
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, et qu'on déplie la classe `Class`
- **THEN** la ligne `Contrainte : cycleHeritage` n'a pas de triangle, et l'arbre ne montre aucune condition

#### Scenario: Formulaire d'une contrainte
- **WHEN** dans cette copie, on sélectionne la contrainte `bornes` de `Feature`
- **THEN** le formulaire montre, dans l'ordre, `Nom` de valeur `bornes`, `Sévérité` sans valeur, `Message` de valeur `contrainte-bornes`, puis `Condition`, dont la première ligne est `Ou`, et aucun champ `Propriété`

#### Scenario: Libellés d'une comparaison
- **WHEN** dans cette copie, on prépare le libellé des conditions de `bornes` et de `cycleHeritage` (voir `object-labels`)
- **THEN** la condition de `bornes` a le libellé `Ou`, ses deuxième et troisième conditions `Comparer : upperBound = -1` et `Comparer : lowerBound ≤ upperBound`, et celle de `cycleHeritage` `Non`, qui contient `Cycle : superClass`

#### Scenario: Libellés en anglais
- **WHEN** la langue courante passe à `en`
- **THEN** les mêmes conditions ont les libellés `Or`, `Compare: upperBound = -1`, `Not` et `Cycle: superClass`

#### Scenario: Sévérité modifiée
- **WHEN** on sélectionne la contrainte `cycleHeritage`, change sa sévérité en `WARNING` et applique
- **THEN** la contrainte a la sévérité `WARNING` dans le document

### Requirement: Barre de menus de l'éditeur
L'éditeur de modèles SHALL déclarer sa barre de menus : « Fichier » (Recharger le modèle, Recharger la configuration, un séparateur, Enregistrer, Ctrl+S, un séparateur, Quitter), puis « Affichage » (« Mode design », Ctrl+Maj+D, et le sous-menu « Langue »). Ses textes SHALL être des libellés de son `app.json`, sauf ceux de `SaveAll`, `Quit` et `ToggleDesign`, textes d'Ortelia. Il ne propose ni Nouveau modèle, ni Ouvrir un modèle…, ni Enregistrer sous….

#### Scenario: Barre en anglais
- **WHEN** l'éditeur de modèles est ouvert, puis passe à `en`
- **THEN** la présentation fournit les menus `File` puis `View` ; `File` a les entrées `Reload the model`, `Reload the configuration`, un séparateur, `Save`, un séparateur, puis `Quit` ; `View` a l'entrée `Design mode` puis le sous-menu `Language`

#### Scenario: Entrées actives à l'ouverture
- **WHEN** l'éditeur de modèles est ouvert en français, sans modification
- **THEN** dans le menu `Fichier`, `Enregistrer` et `Recharger la configuration` sont grisées, et `Recharger le modèle` et `Quitter` sont actives

### Requirement: Valeurs par défaut de l'éditeur de modèles
Dans l'éditeur de modèles, un objet créé par une action SHALL recevoir les valeurs par défaut que le métamodèle déclare : `abstract` à faux pour une classe, `lowerBound` 0 et `upperBound` 1 pour un attribut ou une référence, `identifier` et `unique` à faux pour un attribut, `containment` et `ordered` à vrai pour une référence, la sévérité `ERROR` pour une contrainte.

#### Scenario: Attribut créé dans l'éditeur
- **WHEN** dans l'éditeur de modèles, on déclenche l'action `nouvel-attribut` sur la classe `Personne`
- **THEN** le nouvel attribut a `lowerBound` 0, `upperBound` 1, `identifier` et `unique` à faux, sans nom ni type

#### Scenario: Contrainte créée dans l'éditeur
- **WHEN** dans l'éditeur de modèles, on déclenche l'action `nouvelle-contrainte` sur la classe `Personne`
- **THEN** la nouvelle contrainte a la sévérité `ERROR`, et le formulaire la montre avec la sévérité `ERROR` choisie

#### Scenario: Valeurs écrites dans le fichier du modèle
- **WHEN** dans une copie de l'éditeur de modèles, une référence est créée dans `Personne`, puis le modèle est enregistré
- **THEN** le fichier du modèle contient, pour la nouvelle référence, `"lowerBound": 0`, `"upperBound": 1`, `"containment": true` et `"ordered": true`

#### Scenario: Référence créée ordonnée
- **WHEN** dans l'éditeur de modèles, on déclenche l'action `nouvelle-reference` sur la classe `Personne`
- **THEN** la nouvelle référence a `ordered` à vrai, et le formulaire la montre avec la case `Ordonnée` cochée

### Requirement: Formulaire d'un type de donnée
La présentation de `DataType` de l'éditeur SHALL déclarer un formulaire : le champ `Nom`, la liste `Type de base`, puis le groupe `Chaîne` (`Motif`, `Longueur minimale`, `Longueur maximale`) et le groupe `Nombre` (`Unité`, `Minimum`, `Maximum`). Le groupe `Chaîne` SHALL être visible si le type de base est `String` ou si l'une de ses facettes a une valeur ; le groupe `Nombre`, si le type de base est `Int` ou `Float`, ou si l'un de ses champs a une valeur.

#### Scenario: Type de donnée de base String
- **WHEN** on sélectionne le type de donnée `TexteLong` de l'annuaire, de type de base `String`, sans facette
- **THEN** le formulaire montre `Nom`, `Type de base`, et le groupe `Chaîne` avec `Motif`, `Longueur minimale` et `Longueur maximale` ; le groupe `Nombre` est masqué

#### Scenario: Type de base changé avant Appliquer
- **WHEN** dans ce formulaire, on choisit `Int` dans la liste `Type de base`, sans appliquer
- **THEN** le groupe `Nombre`, avec `Unité`, `Minimum` et `Maximum`, est montré, et le groupe `Chaîne` est masqué

#### Scenario: Type de base sans facette
- **WHEN** on choisit `Boolean` comme type de base d'un type de donnée sans facette
- **THEN** ni le groupe `Chaîne` ni le groupe `Nombre` n'est montré

#### Scenario: Facette sans objet gardée visible
- **WHEN** on choisit `Int` comme type de base d'un type de donnée de type de base `String` qui a le motif `^[A-Z]`
- **THEN** les groupes `Chaîne` et `Nombre` sont tous deux montrés, et le champ `Motif` vaut toujours `^[A-Z]`

#### Scenario: Titres en anglais
- **WHEN** la langue courante passe à `en`, le type de donnée `TexteLong` étant sélectionné
- **THEN** le titre du groupe montré est `Text` ; avec `Int` pour type de base, celui du groupe montré est `Number`

### Requirement: Facette sans objet signalée dans l'éditeur
Dans l'éditeur, une facette qui a une valeur alors que le type de base de son type de donnée ne l'admet pas SHALL être signalée par un avertissement des contraintes du métamodèle (voir `metamodel`), sur le champ de la facette, dans le bandeau et dans l'arbre.

#### Scenario: Motif d'un entier
- **WHEN** on choisit `Int` comme type de base d'un type de donnée qui a le motif `^[A-Z]`, puis qu'on applique
- **THEN** le type de donnée a un problème `WARNING` sur `pattern`, que son champ `Motif` donne avec son message, son bandeau donne 1 avertissement, et la ligne du type de donnée a la marque d'avertissement

### Requirement: Contrainte construite dans l'éditeur
Une contrainte entière, condition comprise, SHALL pouvoir se construire dans l'éditeur, par l'action de création d'une contrainte et le formulaire de la contrainte seuls, puis s'enregistrer dans un fichier de modèle qui se compile avec elle.

#### Scenario: Copie de `bornes`
- **WHEN** dans une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, on crée une contrainte dans la classe `Feature`, puis, dans son formulaire, on saisit le nom `bornesCopie`, construit en lignes la condition de `bornes` (un `Ou` d'un `Non` d'une `Valeur renseignée`, d'une `Comparaison`, d'une `Comparaison d'attributs` et d'un `Et` qui contient un `Non` et une `Comparaison`, avec les chemins, opérateurs et valeurs de `bornes`), applique, puis enregistre
- **THEN** la validation du document ne donne aucun problème pour la nouvelle contrainte ni pour ses conditions, et le fichier écrit se compile comme modèle, où la contrainte `bornesCopie` de `Feature` a la même condition que `bornes`

### Requirement: Jeux de choix de l'éditeur
`ortelia:design/app.json` SHALL déclarer, entre autres, quatre jeux pour ses boîtes de choix :
- `choix-propriete` : une classe montre les propriétés de sa super-classe, déroulées en ligne, puis ses attributs et ses références ; une référence simple, les propriétés de sa classe cible, déroulées en ligne ;
- `choix-propriete-directe`, dérivé du précédent : une référence n'a pas d'enfant ;
- `choix-classe` : le modèle montre ses packages, un package ses packages puis ses classes, une classe rien ;
- `choix-branche` : une classe montre les références de sa super-classe, déroulées en ligne, puis les siennes ; une référence simple de contenance, celles de sa classe cible, déroulées en ligne.

#### Scenario: Propriétés d'un type de donnée
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, et qu'une boîte du jeu `choix-propriete` montre la classe `DataType`
- **THEN** les enfants de sa racine sont `name`, `unit`, `pattern`, `min`, `max`, `minLength`, `maxLength` et `baseType`, et la ligne `baseType` a pour seul enfant `name`

#### Scenario: Arbre de la fenêtre inchangé
- **WHEN** l'éditeur est ouvert, et que l'on déplie la classe `Personne` dans l'arbre de la fenêtre
- **THEN** ses enfants sont ses attributs, sans propriété héritée ni propriété d'une classe cible

### Requirement: Chemins des conditions choisis dans l'éditeur
Dans l'éditeur, le chemin pointé d'une condition SHALL se choisir dans une boîte dont la racine est la classe qui porte la contrainte ou, dans la configuration, celle de l'entrée choisissable ou de la présentation qui contient la condition, à travers des références simples :
- un attribut pour `path` d'un `Compare` et d'un `In`, `path` et `other` d'un `CompareAttributes` ;
- un attribut ou une référence non contenante pour `path` d'un `IsSet` ;
- une référence simple pour `path` d'un `InstanceOf`.

#### Scenario: Chemin pointé choisi et enregistré
- **WHEN** dans une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, on sélectionne la contrainte `facetteMotif` de `DataType`, ouvre la boîte du champ `Chemin` de la ligne `Comparaison`, choisit `pattern`, applique, puis enregistre
- **THEN** dans le fichier écrit, cette comparaison a `"path": "pattern"`, et le fichier se compile comme modèle

### Requirement: Chemins non saisis dans l'éditeur
Dans l'éditeur, les champs des chemins des conditions (`path` de chaque condition, `other` d'un `CompareAttributes`) SHALL être non modifiables (`editable: false`) : un chemin ne se saisit pas, il se choisit dans la boîte.

#### Scenario: Chemin non saisi
- **WHEN** on sélectionne la contrainte `facetteMotif` de `DataType`
- **THEN** le champ `Chemin` de la ligne `Comparaison` est désactivé, et son bouton de choix est actif

### Requirement: Chemins d'un seul maillon dans l'éditeur
Dans l'éditeur, le `path` d'un `Unique`, un attribut de la classe, et celui d'un `Cycle`, une référence simple de la classe, SHALL se choisir dans une boîte de même racine que ceux des autres conditions, qui ne déplie pas les références.

#### Scenario: Chemin d'un cycle
- **WHEN** on sélectionne la contrainte `cycleHeritage` de `Class`, et que l'on ouvre la boîte du champ `Chemin` de la ligne `Cycle`
- **THEN** la ligne `superClass` est sélectionnée, choisissable et sans enfant, et la ligne `name` n'est pas choisissable

#### Scenario: Attribut d'un `Unique`
- **WHEN** on sélectionne la contrainte `packageUnique` de `Package`, et que l'on ouvre la boîte du champ `Chemin` de la ligne `Unique`
- **THEN** la ligne `name` est sélectionnée et choisissable, et les lignes `packages` et `classes` ne le sont pas

### Requirement: Classes choisies dans l'arbre des packages
Dans l'éditeur, la classe d'un `InstanceOf`, le type d'une référence et la super-classe d'une classe SHALL se choisir aussi dans une boîte de source `/`, du jeu `choix-classe`, qui montre le modèle édité puis les modèles importés, et où seules les classes visibles depuis l'objet du champ sont choisissables. La liste de ces champs reste.

#### Scenario: Super-classe choisie dans l'arbre
- **WHEN** l'éditeur montre la classe `Personne` de l'annuaire, que l'on ouvre la boîte du champ `Super-classe`, choisit la classe `Annuaire` dans le package `annuaire`, puis applique
- **THEN** la super-classe de `Personne` est `Annuaire`, et la liste du champ montre `Classe : Annuaire`

#### Scenario: Package non choisissable
- **WHEN** dans cette boîte, on sélectionne la ligne du package `annuaire`
- **THEN** « Choisir » est grisé

#### Scenario: Classe importée choisie dans l'arbre
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `editor.model.json`, montre la référence `model` de `Workspace`, et que l'on ouvre la boîte du champ `Type`
- **THEN** la boîte montre le modèle édité puis `Modèle (ortelia:metamodel)`, et la classe `Model` du package `ortelia` y est choisissable

### Requirement: Modèles des exemples sans erreur de compilation
Ouvert sur chacun des fichiers de modèle des exemples (`annuaire.model.json`, `reseau.model.json`, `metamodel.model.json`), l'éditeur SHALL n'en signaler aucune erreur de compilation : le modèle édité est compilé et ne donne aucun problème de compilation.

#### Scenario: Annuaire
- **WHEN** on ouvre l'éditeur de modèles, sans état de session
- **THEN** le modèle édité est compilé, et la barre d'état n'indique aucune erreur

#### Scenario: Réseau météo et métamodèle
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `../reseau-meteo/reseau.model.json`, puis sur une autre dont elle lit `metamodel.model.json`
- **THEN** dans chacune, l'analyse ne rend aucune erreur de compilation

### Requirement: Erreurs de compilation dans l'éditeur
Dans l'éditeur de modèles, une erreur de compilation du modèle édité SHALL être signalée sur l'objet et le champ fautifs après Appliquer (voir `model-analysis`), sauf si la validation y signale déjà une erreur sur la même propriété.

#### Scenario: Attribut qui redéclare un attribut hérité
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `../reseau-meteo/reseau.model.json`, et que l'on ajoute à la classe `Thermometre` un attribut `modele` de type `String`, puis applique
- **THEN** l'attribut ajouté a une erreur de compilation sur `name`, que son champ `Nom` donne, et la ligne de `Thermometre` a la marque d'erreur

#### Scenario: Motif invalide
- **WHEN** dans l'éditeur, on donne au type de donnée `TexteLong` le motif `[a-z` et applique
- **THEN** `TexteLong` a une erreur de compilation sur `pattern`, que son champ `Motif` donne

#### Scenario: Classe cible sans identifiant
- **WHEN** dans l'éditeur, on ajoute à la classe `Annuaire` une référence non contenante `responsable` de type `Personne`, qui n'a pas d'attribut identifiant, et applique
- **THEN** la référence `responsable` a une erreur de compilation sur `type`

### Requirement: Valeur parmi dans l'éditeur
L'éditeur SHALL présenter une condition `In` sous le nom de classe `Valeur parmi` (`Value among`), de libellé `Valeur parmi : {path}` (`Value among: {path}`), avec l'icône `condition`, son chemin choisi dans la boîte du sélecteur `chemin-attribut` et non modifiable ; et une valeur `InValue` sous le nom de classe `Valeur` (`Value`), de libellé `{value}`.

#### Scenario: Valeur parmi construite
- **WHEN** dans l'éditeur, on crée une contrainte dans la classe `Personne`, choisit `Valeur parmi` comme classe de sa condition, choisit le chemin `nombre_enfants` dans la boîte, ajoute deux valeurs `1` et `2`, nomme la contrainte `peuDEnfants` et applique
- **THEN** la contrainte a pour condition `{ "_type_": "In", "path": "nombre_enfants", "values": [{ "value": "1" }, { "value": "2" }] }`, et l'analyse ne rend aucune erreur de compilation

### Requirement: Libellés des opérateurs de texte
L'éditeur SHALL nommer les littéraux `CONTAINS` et `STARTS_WITH` de `CompareOp` `contient` et `commence par` en français, `contains` et `starts with` en anglais.

#### Scenario: Opérateurs d'un texte
- **WHEN** dans l'éditeur, la ligne `Comparaison` d'une contrainte de `Personne` a le chemin `nom`, et que l'on ouvre sa liste `Opérateur`
- **THEN** la liste propose `=`, `≠`, `contient`, `commence par` et `parmi…`, et en anglais `=`, `≠`, `contains`, `starts with` et `among…`

### Requirement: Facettes de type écrites avec une valeur parmi
Les contraintes `facetteMin` et `facetteMax` du métamodèle SHALL s'écrire avec une condition `In` sur `baseType.name`, de valeurs `Int` et `Float`, et garder leur comportement (voir `metamodel`, « Facettes selon le type de base dans les données »).

#### Scenario: Contrainte facetteMin dans l'éditeur
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, et que l'on sélectionne la contrainte `facetteMin` de `DataType`
- **THEN** sa condition montre une ligne `Ou`, puis une ligne `Non` et sa ligne `Valeur renseignée` de chemin `min`, puis une ligne `Valeur parmi` de chemin `baseType.name` suivie de deux lignes `Valeur`, `Int` et `Float`

### Requirement: Aller à un problème dans l'éditeur
Dans l'éditeur, un clic sur une ligne de la table des problèmes SHALL montrer son objet fautif dans l'arbre et dans le formulaire : l'arbre le révèle et le sélectionne, ou la contrainte qui le contient s'il ne le montre pas, et le formulaire le montre, ses champs fautifs encadrés. Corriger le problème et appliquer le retire de la table, sans changer ce que montrent l'arbre et le formulaire.

#### Scenario: Attribut d'une classe repliée
- **WHEN** dans l'éditeur, on renomme l'attribut `prenom` de `Personne` en `pré nom` et applique, on replie la classe `Personne` dans l'arbre, puis on clique sur la ligne de son problème dans la table `problemes`
- **THEN** la classe `Personne` est dépliée dans l'arbre, l'attribut `pré nom` y est sélectionné, et le formulaire montre cet attribut, son champ `name` donnant le problème

#### Scenario: Condition d'une contrainte
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, qu'une `Comparaison` de la contrainte `bornes` reçoit un chemin qui ne désigne rien, qu'on applique, puis qu'on clique sur la ligne de son problème dans la table `problemes`
- **THEN** l'arbre a pour sélection la contrainte `bornes`, le formulaire la montre, et le champ `Chemin` de la ligne de cette `Comparaison` donne le problème

#### Scenario: Problème corrigé
- **WHEN** après le clic sur le problème de l'attribut `pré nom`, on corrige son nom en `prenom` dans le formulaire et applique
- **THEN** la table `problemes` n'a plus de ligne, l'arbre a toujours pour sélection l'attribut `prenom`, et le formulaire le montre toujours

#### Scenario: Suivi inactif
- **WHEN** dans l'éditeur, on rend inactif le bouton de suivi de l'arbre, on replie la classe `Personne`, puis on clique sur la ligne du problème de l'attribut `pré nom` dans la table `problemes`
- **THEN** la classe `Personne` reste repliée dans l'arbre, et le formulaire montre l'attribut `pré nom`

#### Scenario: Langue changée
- **WHEN** la ligne du problème de l'attribut `pré nom` est sélectionnée, puis la langue courante passe à `en`
- **THEN** la table `problemes` a pour en-têtes `Severity`, `Message`, `Object`, `Property` et `Location`, la même ligne est sélectionnée, et le formulaire montre toujours l'attribut `pré nom`

### Requirement: Classes homonymes dans le modèle édité
Dans l'éditeur de modèles, deux packages SHALL pouvoir déclarer chacun une classe de même nom. Les références vers chacune SHALL se choisir dans les listes et les boîtes de choix, se montrer par la forme écrite de leur nom (voir `qualified-names`) et s'enregistrer sans ambiguïté, et le modèle enregistré SHALL se compiler.

#### Scenario: Deux classes Personne
- **WHEN** sur une copie de `test-data`, on crée dans le modèle un package `rh` avec une classe `Personne`, on choisit pour une référence de `rh.Personne` le type `Personne` de `rh` dans la liste, applique, puis enregistre
- **THEN** la validation ne donne aucun problème, le libellé de la référence montre `rh.Personne`, celui de `personnes` d'`Annuaire` montre `annuaire.Personne`, et le fichier enregistré se compile comme un modèle

### Requirement: Imports dans l'éditeur
L'éditeur SHALL montrer chaque import du modèle édité dans l'arbre, sous le modèle et avant ses packages, avec le libellé `Import : <modèle>` (`Import: <model>` en anglais) et l'icône `import`. L'entrée « Nouvel import » du menu contextuel du modèle SHALL créer un import à la fin des imports du modèle ; le formulaire d'un import a le champ `Modèle`. Un import créé, nommé puis enregistré SHALL être écrit dans la liste `imports` du fichier du modèle.

#### Scenario: Import créé et enregistré
- **WHEN** dans une copie de `test-data`, l'éditeur crée un import dans le modèle, lui donne pour modèle `ortelia:metamodel`, applique puis enregistre
- **THEN** l'arbre montre `Import : ortelia:metamodel` avant `Package : annuaire`, avec l'icône `import`, et `annuaire/annuaire.model.json` a pour `imports` la liste `[{ "model": "ortelia:metamodel" }]`

### Requirement: Modèles importés dans l'éditeur
`editor.model.json` SHALL déclarer la classe `ImportedModels`, de liste de contenance `models` de `Model`, et la référence de contenance obligatoire `imported` de `Workspace`, de type `ImportedModels`. L'arbre de l'éditeur SHALL montrer le nœud `Modèles importés` (`Imported models` en anglais), avec son icône, après les types de base, déplié à l'ouverture comme eux, et sous lui un modèle par fichier importé, replié. Ouvert sur `editor.model.json`, l'éditeur SHALL n'avoir aucune référence non résolue, aucune erreur de compilation, et proposer les classes du métamodèle dans les listes de types.

#### Scenario: Éditeur ouvert sur son propre modèle
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `editor.model.json`
- **THEN** il n'y a aucune référence non résolue, aucune erreur de compilation, et l'arbre montre, sous `Modèles importés`, les lignes repliées `Modèle (ortelia:metamodel)` et `Modèle (ortelia:app)`

#### Scenario: Nœud vide
- **WHEN** on ouvre l'éditeur de modèles, dont le modèle édité n'a pas d'import
- **THEN** l'arbre montre le nœud `Modèles importés`, sans enfant, après `Types de base`

### Requirement: Éditeur d'essai
Les tests des actions de source SHALL disposer d'une application d'essai, l'éditeur d'essai, écrit dans un dossier temporaire par une aide des tests (`ortelia_service::test_apps::copy_test_editor`, derrière la feature `test-support`) à partir des fichiers inclus de l'application de design (son `app.json`, `editor.model.json`, `base-types.json`, ses icônes), à côté d'une copie du modèle de l'annuaire, qui a les mêmes sources, vues et présentations que l'éditeur de modèles, et dont la barre de menus déclare le menu « Fichier » avec Nouveau modèle (Ctrl+N), Ouvrir un modèle… (Ctrl+O), Recharger le modèle, un séparateur, Enregistrer (`SaveAll`, Ctrl+S), Enregistrer sous… (Ctrl+Maj+S), un séparateur et Quitter (`Quit`), puis le menu « Affichage », avec le sous-menu « Langue ». Nouveau modèle, Ouvrir un modèle…, Recharger le modèle et Enregistrer sous… SHALL être des actions de source qui nomment la source `modele` (`NewSource`, `OpenSource`, `ReloadSource`, `SaveSourceAs`). Un test l'ouvre sur une copie du modèle de l'annuaire ; ce n'est pas un exemple, et Ortelia ne l'inclut pas.

#### Scenario: Ouverture de l'éditeur d'essai
- **WHEN** un test ouvre l'éditeur d'essai sur une copie de `annuaire.model.json`, sans état de session
- **THEN** il s'ouvre sans erreur, sans avertissement ni problème de validation, et le menu `Fichier` a les entrées `Nouveau modèle`, `Ouvrir un modèle…`, `Recharger le modèle`, un séparateur, `Enregistrer`, `Enregistrer sous…`, un séparateur, puis `Quitter`

#### Scenario: Modèle neuf enregistré sous un autre nom
- **WHEN** dans l'éditeur d'essai, on choisit Nouveau modèle, crée un package `essai` puis une classe `Chose` concrète, nomme les deux, puis Enregistrer sous… dans un dossier temporaire
- **THEN** le fichier écrit se compile comme modèle, avec le format `0.9`, le package `essai` et la classe `Chose`

### Requirement: Modèle et sources de l'éditeur
Le modèle racine de l'éditeur SHALL être `ortelia:design/editor.model.json`, qui importe `ortelia:metamodel` et `ortelia:app`. L'éditeur a quatre sources : `modele` (`/model`) et `application` (`/application`), sans fichier, dont l'emplacement est donné à l'ouverture ; `types-de-base`, en lecture seule, qui lit `base-types.json` dans `/baseTypes/types` ; `modeles-importes`, source `ModelImports` qui suit `modele` et remplit `/imported/models`.

#### Scenario: Modèle seul
- **WHEN** on ouvre l'éditeur de modèles, sans configuration
- **THEN** `Workspace.application` est vide, la source `application` n'a pas d'emplacement, et les trois autres sources sont lues

### Requirement: Super-classe dans le libellé d'une classe
Dans l'arbre de l'éditeur, le libellé d'une classe qui a une super-classe SHALL être suivi de `<- ` et du nom de sa super-classe, en italique. Celui d'une classe sans super-classe reste `Classe : <nom>`.

#### Scenario: Classe qui hérite
- **WHEN** dans l'éditeur, on donne à la classe `Personne` la super-classe `Annuaire`
- **THEN** le libellé de son nœud est `Classe : Personne <- Annuaire`, dont `<- Annuaire` en italique

#### Scenario: Super-classe retirée
- **WHEN** on retire ensuite la super-classe de `Personne`
- **THEN** le libellé de son nœud est `Classe : Personne`

#### Scenario: Super-classe en anglais
- **WHEN** `Personne` a la super-classe `Annuaire`, et que la langue courante passe à `en`
- **THEN** le libellé de son nœud est `Class: Personne <- Annuaire`

### Requirement: Unité choisie dans l'éditeur
Le champ `Unité` d'un attribut et d'un type de donnée SHALL avoir un bouton qui ouvre une boîte de choix : les grandeurs d'Ortelia, puis celles de l'application, et sous chacune ses unités, avec leur symbole. Seule une unité SHALL être choisissable. Le champ SHALL rester modifiable, pour une unité que le catalogue n'a pas.

#### Scenario: Unité d'un attribut
- **WHEN** dans le formulaire de l'attribut `altitude`, on ouvre la boîte de l'unité et choisit `km` sous `Distance`, puis applique
- **THEN** le modèle enregistré donne à `altitude` l'unité `km`

#### Scenario: Unité d'un type de donnée
- **WHEN** on donne l'unité `degC` au type de donnée `Temperature`, et que l'on applique
- **THEN** dans l'aperçu, le libellé des attributs de ce type se termine par `(°C)`

#### Scenario: Unité saisie
- **WHEN** on saisit `hPa` dans le champ, et que l'on applique
- **THEN** l'unité de l'attribut est `hPa`

### Requirement: Unité du conteneur dans l'éditeur
Le formulaire d'un attribut SHALL permettre de déclarer `unitFrom` : sa classe et son attribut se choisissent chacun dans une boîte, qui ne propose, pour l'attribut, que ceux de la classe choisie. Renommer la classe ou l'attribut cité SHALL mettre à jour `unitFrom`.

#### Scenario: Unité lue sur le capteur
- **WHEN** dans le formulaire de l'attribut `valeur`, on déclare une unité lue sur un conteneur, choisit la classe `Capteur` puis l'attribut `unite`, et applique
- **THEN** le modèle enregistré donne à `valeur` `"unitFrom": { "of": "Capteur", "path": "unite" }`

#### Scenario: Attribut renommé
- **WHEN** on renomme `unite` en `unite_mesure`
- **THEN** le modèle n'a pas d'erreur, et `unitFrom` cite `unite_mesure`

### Requirement: Coordonnée dans l'éditeur de modèle
Le formulaire d'un type de donnée SHALL proposer sa coordonnée, « Latitude » ou « Longitude », parmi ses propriétés de nombre.

#### Scenario: Type déclaré latitude
- **WHEN** on choisit « Latitude » pour le type `Latitude`, de base `Float` et d'unité `deg`, et que l'on applique
- **THEN** le modèle enregistré donne à ce type `"coordinate": "latitude"`, sans erreur

### Requirement: Valeurs distinctes dans l'éditeur
Dans l'éditeur, le formulaire d'un attribut SHALL avoir une case `Valeurs distinctes` (`Distinct values` en anglais) pour `unique`, montrée seulement quand la borne supérieure est `*` ou au moins 2, ou quand elle est cochée.

#### Scenario: Case montrée
- **WHEN** dans l'éditeur, on sélectionne l'attribut `prenom`, puis saisit `*` dans le champ `Borne supérieure`
- **THEN** la case `Valeurs distinctes`, absente avant, est montrée, décochée

#### Scenario: Case gardée
- **WHEN** elle est cochée, et que la borne supérieure redevient 1
- **THEN** la case reste montrée, et l'attribut appliqué a un avertissement sur `unique`
