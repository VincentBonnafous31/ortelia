## MODIFIED Requirements

### Requirement: Application de l'éditeur de modèles
`examples/model-editor/app.json` SHALL décrire une application dont le modèle racine est `editor.model.json`, qui déclare les classes de l'éditeur et importe le métamodèle intégré (`ortelia:metamodel`), de racine `Workspace`, avec deux sources au format `json` : `modele`, qui lit `../annuaire/annuaire.model.json` dans la branche `/model`, et `types-de-base`, en lecture seule, qui lit `base-types.json` dans la branche `/baseTypes/types`. Ouverte sans état de session, elle SHALL s'ouvrir sans erreur, sans avertissement ni problème de validation, dans chacune de ses langues, `fr` et `en`.

#### Scenario: Ouverture en français
- **WHEN** on ouvre `examples/model-editor`, sans état de session
- **THEN** l'application s'ouvre sans erreur, sans avertissement ni problème de validation, la langue courante est `fr`, et la fenêtre a pour titre `Éditeur de modèles`

#### Scenario: Ouverture en anglais
- **WHEN** on ouvre `examples/model-editor`, puis que la langue courante passe à `en`
- **THEN** il n'y a toujours aucun avertissement, et la fenêtre a pour titre `Model editor`

#### Scenario: Métamodèle intégré cité
- **WHEN** le système lit `examples/model-editor/app.json`
- **THEN** `model.file` vaut `editor.model.json`, et ce fichier a pour seul import `ortelia:metamodel`

### Requirement: Arbre du modèle édité
Chaque nœud de l'arbre de l'éditeur SHALL dire le genre de son objet par son libellé : l'espace de travail `Espace de travail`, le modèle `Modèle`, le groupe des types de base `Types de base`, un type de base `Type de base : <nom>`, un package `Package : <nom>`, une classe `Classe : <nom>`, un énuméré `Énuméré : <nom>`, un type de donnée `Type de donnée : <nom>`, un import `Import : <modèle>`, un attribut `Attribut <nom> : <type>`, une référence `Référence <nom> : <type>`, une contrainte `Contrainte : <nom>`, un littéral par son nom. Sous l'espace de travail, l'arbre montre le modèle, puis les types de base. Sous le modèle, l'arbre montre ses imports, puis ses packages.

#### Scenario: Deux premiers niveaux
- **WHEN** on ouvre `examples/model-editor`
- **THEN** sous `Modèle`, l'arbre montre `Package : annuaire`, puis sous lui `Classe : Racine`, `Classe : Annuaire`, `Classe : Personne`, `Énuméré : SituationFamiliale` et `Type de donnée : TexteLong`, repliés

#### Scenario: Espace de travail et types de base
- **WHEN** on ouvre `examples/model-editor`
- **THEN** l'arbre montre, dans l'ordre : `Espace de travail`, `Modèle` et sa branche, puis `Types de base` et ses six types de base

#### Scenario: Attributs et références
- **WHEN** on déplie `Classe : Personne` et `Classe : Annuaire`
- **THEN** sous `Classe : Personne`, le premier enfant est `Attribut nom : String`, et sous `Classe : Annuaire`, l'unique enfant est `Référence personnes : Personne`

#### Scenario: Libellés en anglais
- **WHEN** la langue courante passe à `en`
- **THEN** le premier nœud est `Workspace`, le nœud du package est `Package: annuaire`, celui de la classe `Personne` est `Class: Personne`, et celui du type `String` est `Base type: String`

### Requirement: Créer et supprimer dans l'arbre
Le menu contextuel de l'arbre SHALL proposer, pour l'objet sélectionné seul, dans le sous-menu « Nouveau », les créations que sa classe permet, puis, après un séparateur, la suppression : sous le modèle, un import, un package ; sous un package, un package, une classe, un énuméré, un type de donnée ; sous une classe, un attribut, une référence, une contrainte ; sous un énuméré, un littéral. L'espace de travail, le modèle, le groupe des types de base et les types de base MUST NOT être supprimables, et aucune création n'est proposée sous l'espace de travail, le groupe des types de base ou un type de base.

#### Scenario: Menu d'une classe
- **WHEN** on fait un clic droit sur le nœud `Classe : Personne`
- **THEN** le menu propose le sous-menu `Nouveau`, avec `Nouvel attribut`, `Nouvelle référence` et `Nouvelle contrainte`, puis un séparateur, puis `Supprimer`

#### Scenario: Menu de la racine
- **WHEN** on fait un clic droit sur le nœud `Espace de travail`
- **THEN** aucun menu ne s'ouvre

#### Scenario: Menu du modèle
- **WHEN** on fait un clic droit sur le nœud `Modèle`
- **THEN** le menu ne propose que le sous-menu `Nouveau`, avec les entrées `Nouvel import` puis `Nouveau package`

#### Scenario: Pas de menu sur un type de base
- **WHEN** on fait un clic droit sur le nœud `Type de base : String`
- **THEN** aucun menu ne s'ouvre

### Requirement: Icônes de l'arbre de l'éditeur
Chaque nœud de l'arbre de l'éditeur SHALL montrer une icône selon le genre de son objet : `espace` pour l'espace de travail, `modele` pour le modèle, `import` pour un import, `types-de-base` pour le groupe des types de base, `type-de-base` pour un type de base, `package` pour un package, `classe` pour une classe concrète et `classe-abstraite` pour une classe abstraite, `enumere` pour un énuméré, `type-de-donnee` pour un type de donnée, `attribut` pour un attribut, `reference` pour une référence, `contrainte` pour une contrainte, `litteral` pour un littéral. Un attribut ou une référence SHALL porter en bas à droite une décoration selon ses bornes, une au plus : aucune pour `0..1` (bornes absentes), `un` (un trait) pour `1`, `multiple` (une `*`) pour `0..*`, `un-ou-plus` (un `+`) pour `1..*`, et `intervalle` (deux points joints par un tiret) pour toutes les autres bornes (`n..m` : borne inférieure de 2 ou plus, ou borne supérieure finie au-delà de 1). Une borne absente vaut sa valeur par défaut (0 pour l'inférieure, 1 pour la supérieure). Les icônes sont des fichiers SVG de `examples/model-editor/icons/`, dessinés pour Ortelia.

#### Scenario: Genres distingués
- **WHEN** on ouvre `examples/model-editor`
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

### Requirement: Modèle construit de zéro
Dans l'éditeur, un modèle commencé par Nouveau modèle, complété par les actions de création et le formulaire, puis enregistré par Enregistrer sous…, SHALL donner un fichier de modèle que l'application qui le cite lit tel quel.

#### Scenario: Modèle de l'annuaire réenregistré
- **WHEN** dans une copie de `examples`, l'éditeur ouvre par Ouvrir un modèle… `annuaire/annuaire.model.json`, puis l'enregistre par Enregistrer sous… dans `annuaire/copie.model.json`, et que l'annuaire de la copie cite ce fichier au lieu de `annuaire.model.json`
- **THEN** l'annuaire s'ouvre sans erreur, avec ses dix personnes

#### Scenario: Modèle neuf enregistré
- **WHEN** dans l'éditeur, on choisit Nouveau modèle, crée un package `essai` puis une classe `Chose` concrète, nomme les deux, puis Enregistrer sous… dans un dossier temporaire
- **THEN** le fichier écrit se compile comme modèle, avec le format `0.8`, le package `essai` et la classe `Chose`


## ADDED Requirements

### Requirement: Imports dans l'éditeur
L'éditeur SHALL montrer chaque import du modèle édité dans l'arbre, sous le modèle et avant ses packages, avec le libellé `Import : <modèle>` (`Import: <model>` en anglais) et l'icône `import`. « Nouveau > Nouvel import » SHALL créer un import à la fin des imports du modèle ; le formulaire d'un import a le champ `Modèle`. Un import créé, nommé puis enregistré SHALL être écrit dans la liste `imports` du fichier du modèle.

#### Scenario: Import créé et enregistré
- **WHEN** dans une copie de `examples`, l'éditeur crée un import dans le modèle, lui donne pour modèle `ortelia:metamodel`, applique puis enregistre
- **THEN** l'arbre montre `Import : ortelia:metamodel` avant `Package : annuaire`, avec l'icône `import`, et `annuaire/annuaire.model.json` a pour `imports` la liste `[{ "model": "ortelia:metamodel" }]`
