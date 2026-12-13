# Spec Delta

## MODIFIED Requirements

### Requirement: Modèle construit de zéro
Dans l'éditeur, un modèle commencé par Nouveau modèle, complété par les actions de création et le formulaire, puis enregistré par Enregistrer sous…, SHALL donner un fichier de modèle que l'application qui le cite lit tel quel.

#### Scenario: Modèle de l'annuaire réenregistré
- **WHEN** dans une copie de `examples`, l'éditeur ouvre par Ouvrir un modèle… `annuaire/annuaire.model.json`, puis l'enregistre par Enregistrer sous… dans `annuaire/copie.model.json`, et que l'annuaire de la copie cite ce fichier au lieu de `annuaire.model.json`
- **THEN** l'annuaire s'ouvre sans erreur, avec ses dix personnes

#### Scenario: Modèle neuf enregistré
- **WHEN** dans l'éditeur, on choisit Nouveau modèle, crée un package `essai` puis une classe `Chose` concrète, nomme les deux, puis Enregistrer sous… dans un dossier temporaire
- **THEN** le fichier écrit se compile comme modèle, avec le format `0.7`, le package `essai` et la classe `Chose`

## ADDED Requirements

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
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, et que l'on sélectionne la contrainte `facetteMin` de `DataType`
- **THEN** sa condition montre une ligne `Ou`, puis une ligne `Non` et sa ligne `Valeur renseignée` de chemin `min`, puis une ligne `Valeur parmi` de chemin `baseType.name` suivie de deux lignes `Valeur`, `Int` et `Float`
