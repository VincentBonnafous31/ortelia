# Spec Delta

## MODIFIED Requirements

### Requirement: Créer et supprimer dans l'arbre
Le menu contextuel de l'arbre SHALL proposer, pour l'objet sélectionné seul, dans le sous-menu « Nouveau », les créations que sa classe permet, puis, après un séparateur, la suppression : sous le modèle, un package ; sous un package, un package, une classe, un énuméré, un type de donnée ; sous une classe, un attribut, une référence, une contrainte ; sous un énuméré, un littéral. L'espace de travail, le modèle, le groupe des types de base et les types de base MUST NOT être supprimables, et aucune création n'est proposée sous l'espace de travail, le groupe des types de base ou un type de base.

#### Scenario: Menu d'une classe
- **WHEN** on fait un clic droit sur le nœud `Classe : Personne`
- **THEN** le menu propose le sous-menu `Nouveau`, avec `Nouvel attribut`, `Nouvelle référence` et `Nouvelle contrainte`, puis un séparateur, puis `Supprimer`

#### Scenario: Menu de la racine
- **WHEN** on fait un clic droit sur le nœud `Espace de travail`
- **THEN** aucun menu ne s'ouvre

#### Scenario: Menu du modèle
- **WHEN** on fait un clic droit sur le nœud `Modèle`
- **THEN** le menu ne propose que le sous-menu `Nouveau`, avec la seule entrée `Nouveau package`

#### Scenario: Pas de menu sur un type de base
- **WHEN** on fait un clic droit sur le nœud `Type de base : String`
- **THEN** aucun menu ne s'ouvre

## ADDED Requirements

### Requirement: Barre de menus de l'éditeur
L'éditeur de modèles SHALL déclarer sa barre de menus : le menu « Fichier », avec Enregistrer (action `SaveAll`, raccourci Ctrl+S), un séparateur et Quitter (action `Quit`), puis le menu « Affichage », avec le sous-menu « Langue ». Ses textes SHALL être des libellés de son `app.json`, en français et en anglais, sauf ceux de `SaveAll` et `Quit`, textes d'Ortelia.

#### Scenario: Barre en anglais
- **WHEN** l'éditeur de modèles est ouvert, puis passe à `en`
- **THEN** la présentation fournit les menus `File` puis `View` ; `File` a les entrées `Save`, un séparateur, puis `Quit` ; `View` a le sous-menu `Language`
