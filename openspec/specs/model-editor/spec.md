# model-editor Specification

## Purpose

Décrire l'application de l'éditeur de modèles (`examples/model-editor`), construite sans code avec Ortelia : elle édite un fichier de modèle comme des données dont le modèle est le métamodèle, avec un arbre, un formulaire et des actions.

## Requirements

### Requirement: Application de l'éditeur de modèles
`examples/model-editor/app.json` SHALL décrire une application dont le modèle est le métamodèle (`metamodel.model.json`, racine `Model`) et dont l'unique source, `modele`, au format `json`, lit `../annuaire/annuaire.model.json` à la racine (`/`). Ouverte sans état de session, elle SHALL s'ouvrir sans erreur ni avertissement, dans chacune de ses langues, `fr` et `en`.

#### Scenario: Ouverture en français
- **WHEN** on ouvre `examples/model-editor`, sans état de session
- **THEN** l'application s'ouvre sans erreur ni avertissement, la langue courante est `fr`, et la fenêtre a pour titre `Éditeur de modèles`

#### Scenario: Ouverture en anglais
- **WHEN** on ouvre `examples/model-editor`, puis que la langue courante passe à `en`
- **THEN** il n'y a toujours aucun avertissement, et la fenêtre a pour titre `Model editor`

### Requirement: Disposition de l'éditeur
La fenêtre de l'éditeur SHALL être partagée entre la vue arbre `arbre`, à gauche, qui part de la racine avec deux niveaux dépliés, et la vue formulaire `proprietes`, à droite, sans classe déclarée.

#### Scenario: Deux vues
- **WHEN** on ouvre `examples/model-editor`
- **THEN** la fenêtre montre la vue arbre `arbre` à gauche et la vue formulaire `proprietes` à droite, sans objet montré

### Requirement: Arbre du modèle édité
Chaque nœud de l'arbre de l'éditeur SHALL dire le genre de son objet par son libellé : un package `Package : <nom>`, une classe `Classe : <nom>`, un énuméré `Énuméré : <nom>`, un type de donnée `Type de donnée : <nom>`, un attribut `Attribut <nom> : <type>`, une référence `Référence <nom> : <type>`, une contrainte `Contrainte : <nom>`, un littéral par son nom.

#### Scenario: Deux premiers niveaux
- **WHEN** on ouvre `examples/model-editor`
- **THEN** l'arbre montre, dans l'ordre : `Modèle`, `Package : annuaire`, puis sous lui `Classe : Racine`, `Classe : Annuaire`, `Classe : Personne`, `Énuméré : SituationFamiliale` et `Type de donnée : TexteLong`, repliés

#### Scenario: Attributs et références
- **WHEN** on déplie `Classe : Personne` et `Classe : Annuaire`
- **THEN** sous `Classe : Personne`, le premier enfant est `Attribut nom : String`, et sous `Classe : Annuaire`, l'unique enfant est `Référence personnes : Personne`

#### Scenario: Libellés en anglais
- **WHEN** la langue courante passe à `en`
- **THEN** le nœud du package est `Package: annuaire`, et celui de la classe `Personne` est `Class: Personne`

### Requirement: Formulaire de l'objet sélectionné
L'arbre SHALL envoyer sa sélection sur le canal `selection`, que le formulaire reçoit : le formulaire SHALL montrer l'objet sélectionné seul, dans le formulaire déduit de sa classe réelle.

#### Scenario: Classe sélectionnée
- **WHEN** on clique sur le nœud `Classe : Personne`
- **THEN** le formulaire montre les champs `Nom`, `Super-classe` et `Abstraite`, et le champ `Nom` vaut `Personne`

#### Scenario: Référence sélectionnée
- **WHEN** on clique sur le nœud `Référence personnes : Personne`
- **THEN** le formulaire montre les champs de `Feature` puis ceux de `Reference` : `Nom` vaut `personnes`, `Borne supérieure` vaut `*`, et `Type` vaut `Personne`

### Requirement: Version du format non modifiable
Le champ de la version du format d'un modèle (`Model.formatVersion`) SHALL être non modifiable dans l'éditeur (voir `form-editing`).

#### Scenario: Racine sélectionnée
- **WHEN** on clique sur le nœud `Modèle`
- **THEN** le champ `Version du format` vaut `0.2` et il est désactivé, alors que le formulaire montre un objet

### Requirement: Borne supérieure illimitée
Dans l'éditeur, une borne supérieure (`Feature.upperBound`) de valeur -1 SHALL être montrée `*`, et la saisie de `*` dans son champ SHALL donner -1 (voir `class-presentations`).

#### Scenario: Attribut rendu multiple
- **WHEN** sur une copie de `examples` dans un dossier temporaire, on sélectionne `Attribut prenom : String`, saisit `*` dans le champ `Borne supérieure`, quitte le champ, applique, puis enregistre
- **THEN** le champ affiche `*`, et dans le fichier de modèle enregistré, l'attribut `prenom` a `"upperBound": -1`

### Requirement: Créer et supprimer dans l'arbre
Le menu contextuel de l'arbre SHALL proposer, pour l'objet sélectionné seul, les créations que sa classe permet et la suppression : sous la racine, un package ; sous un package, un package, une classe, un énuméré, un type de donnée ; sous une classe, un attribut, une référence, une contrainte ; sous un énuméré, un littéral. La racine MUST NOT être supprimable.

#### Scenario: Menu d'une classe
- **WHEN** on fait un clic droit sur le nœud `Classe : Personne`
- **THEN** le menu propose `Nouvel attribut`, `Nouvelle référence`, `Nouvelle contrainte` puis `Supprimer`

#### Scenario: Menu de la racine
- **WHEN** on fait un clic droit sur le nœud `Modèle`
- **THEN** le menu ne propose que `Nouveau package`

### Requirement: Modèle enregistré utilisable
Un modèle modifié dans l'éditeur puis enregistré SHALL rester un fichier de modèle valide, que le système relit et compile comme un modèle.

#### Scenario: Attribut renommé
- **WHEN** sur une copie de `examples` dans un dossier temporaire, on renomme l'attribut `notes` de `Personne` en `remarques`, applique, puis enregistre
- **THEN** le fichier de modèle enregistré se compile comme un modèle, et la classe `Personne` y a un attribut `remarques` et plus d'attribut `notes`

### Requirement: Icônes de l'arbre de l'éditeur
Chaque nœud de l'arbre de l'éditeur SHALL montrer une icône selon le genre de son objet : `modele` pour le modèle, `package` pour un package, `classe` pour une classe concrète et `classe-abstraite` pour une classe abstraite, `enumere` pour un énuméré, `type-de-donnee` pour un type de donnée, `attribut` pour un attribut, `reference` pour une référence, `contrainte` pour une contrainte, `litteral` pour un littéral. Un attribut ou une référence dont la borne supérieure vaut -1 ou dépasse 1 SHALL porter la décoration `multiple` (une `*`), en bas à droite. Les icônes sont des fichiers SVG de `examples/model-editor/icons/`, dessinés pour Ortelia.

#### Scenario: Genres distingués
- **WHEN** on ouvre `examples/model-editor`
- **THEN** les lignes `Modèle`, `Package : annuaire`, `Classe : Personne`, `Énuméré : SituationFamiliale` et `Type de donnée : TexteLong` ont les icônes `modele`, `package`, `classe`, `enumere` et `type-de-donnee`

#### Scenario: Référence multiple et attribut simple
- **WHEN** on déplie `Classe : Annuaire` et `Classe : Personne`
- **THEN** la ligne `Référence personnes : Personne` a l'icône `reference` décorée de `multiple`, et la ligne `Attribut nom : String` l'icône `attribut` sans décoration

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
