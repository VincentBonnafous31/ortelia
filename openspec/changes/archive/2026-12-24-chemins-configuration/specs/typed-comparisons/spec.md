## MODIFIED Requirements

### Requirement: Classe de contexte d'une condition
La classe de contexte d'une condition SHALL être la classe, dans le modèle partiel de l'analyse (voir `model-analysis`), que compile l'objet source du sélecteur de son chemin (voir `object-chooser`) : la classe qui porte la contrainte, celle de la présentation, ou celle de l'entrée choisissable. Sans sélecteur, c'est celle que compile l'objet `Class` qui contient la condition. Sans modèle de l'analyse, ou quand cet objet n'y est pas compilé, la condition n'a pas de classe de contexte : ses champs se montrent sans typage, comme le texte de leur attribut, et sa liste d'opérateurs les propose tous.

#### Scenario: Contrainte d'une classe
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, et que l'on sélectionne la contrainte `bornes` de `Feature`
- **THEN** la classe de contexte des conditions de `bornes` est la classe `Feature` du modèle de l'analyse

#### Scenario: Classe renommée sans appliquer
- **WHEN** dans l'éditeur, on renomme la classe `Personne` en `Individu` sans appliquer, puis on sélectionne une contrainte de cette classe
- **THEN** la classe de contexte de ses conditions est toujours la classe compilée depuis cet objet, et ses chemins se résolvent comme avant

#### Scenario: Condition d'un champ de la configuration
- **WHEN** dans l'annuaire en mode design, le champ `nom` du formulaire de `Personne` reçoit pour condition `visible` une `Comparaison` de chemin `situation`
- **THEN** sa liste `Valeur` propose les littéraux de `situation`, et sa liste `Opérateur` finit par `parmi…`

#### Scenario: Deux classes dans un même formulaire
- **WHEN** un sélecteur de la configuration accepte deux classes, chacune sous une condition
- **THEN** la valeur de chaque condition se montre selon l'attribut de sa propre classe
