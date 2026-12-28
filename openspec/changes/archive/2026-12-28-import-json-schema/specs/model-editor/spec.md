## MODIFIED Requirements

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
