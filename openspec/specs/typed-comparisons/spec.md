# typed-comparisons Specification

## Purpose

Éditer les conditions du métamodèle intégré selon le type de l'attribut qu'elles désignent : valeur saisie ou choisie selon ce type, opérateurs permis seulement, cases des littéraux d'une valeur parmi, second attribut d'une comparaison d'attributs du même type.

## Requirements

### Requirement: Conditions du métamodèle intégré reconnues
Les comportements de cette capacité SHALL valoir pour les objets des classes `Compare`, `CompareAttributes`, `In` et `InValue` du métamodèle intégré (voir `metamodel`, « Métamodèle intégré à Ortelia »), reconnues par leur identité, et pour eux seuls, montrés dans un formulaire ou dans une ligne d'un contenu. Aucune déclaration de `app.json` ne les active.

#### Scenario: Éditeur de modèles
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, et que l'on sélectionne la contrainte `bornes`
- **THEN** la valeur `-1` de la ligne `Comparaison` de chemin `upperBound` se montre dans un champ de nombre

#### Scenario: Classe homonyme d'une application
- **WHEN** une application, dont le modèle ne cite pas `ortelia:metamodel`, déclare une classe `Compare` aux attributs `path`, `op` et `value`, et montre un de ses objets dans un formulaire
- **THEN** le champ `value` se montre comme le champ de texte de son attribut, sans typage

### Requirement: Classe de contexte d'une condition
La classe de contexte d'une condition SHALL être la classe, dans le modèle partiel de l'analyse (voir `model-analysis`), que compile l'objet source du sélecteur de son chemin (voir `object-chooser`) : la classe qui porte la contrainte, celle de la présentation, ou celle de l'entrée choisissable. Sans sélecteur, c'est celle que compile l'objet `Class` qui contient la condition. Sans modèle de l'analyse, ou quand cet objet n'y est pas compilé, la condition n'a pas de classe de contexte : ses champs se montrent sans typage, comme le texte de leur attribut, et sa liste d'opérateurs les propose tous.

#### Scenario: Contrainte d'une classe
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, et que l'on sélectionne la contrainte `bornes` de `Feature`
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

### Requirement: Valeur selon le type
Le champ `value` d'une ligne `Compare` ou `InValue` SHALL se montrer selon le type de l'attribut que désigne le chemin du `Compare`, ou de l'`In` qui contient la valeur : texte, nombre, date avec calendrier, date-heure, liste `vrai` / `faux`, liste des noms des littéraux. La valeur MUST être montrée selon la langue courante et écrite dans la forme des fichiers de données. Sans type, c'est un champ de texte.

#### Scenario: Nombre décimal en français
- **WHEN** dans l'éditeur, la ligne `Comparaison` d'une contrainte de `Personne` a le chemin `taille`, la langue courante est `fr`, et l'on saisit `1,75` dans `Valeur` puis quitte le champ
- **THEN** la valeur de la comparaison dans la copie de travail est `1.75`

#### Scenario: Date choisie dans le calendrier
- **WHEN** dans l'éditeur, la ligne `Comparaison` d'une contrainte de `Personne` a le chemin `date_naissance`, et que l'on choisit le 12 mars 1985 dans le calendrier de `Valeur`
- **THEN** la valeur de la comparaison est `1985-03-12`, et le champ montre `12/03/1985` en français

#### Scenario: Littéral choisi dans une liste
- **WHEN** dans l'éditeur, la ligne `Comparaison` d'une contrainte de `Personne` a le chemin `situation`, et que l'on ouvre la liste `Valeur`
- **THEN** la liste propose `CELIBATAIRE`, `MARIE`, `PACSE`, `DIVORCE` et `VEUF`, et choisir `MARIE` donne la valeur `MARIE`

#### Scenario: Booléen choisi dans une liste
- **WHEN** dans l'éditeur, la ligne `Comparaison` d'une contrainte de `Personne` a le chemin `contact_autorise`, et que l'on choisit `vrai` dans la liste `Valeur`
- **THEN** la valeur de la comparaison est `true`

#### Scenario: Valeur illisible
- **WHEN** dans l'éditeur, la ligne `Comparaison` d'une contrainte de `Personne` a le chemin `nombre_enfants` et la valeur `2`, et que l'on saisit `deux` dans `Valeur` puis quitte le champ
- **THEN** le texte `deux` est abandonné et le champ montre à nouveau `2`, comme le champ d'un attribut entier (voir `form-editing`, « Texte illisible »)

#### Scenario: Chemin non résolu
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` où une contrainte de `Personne` compare le chemin `age`, qui ne désigne rien, à `30`
- **THEN** sa ligne `Comparaison` montre la valeur `30` dans un champ de texte

### Requirement: Opérateurs selon le type
La liste `Opérateur` d'une ligne `Compare` ou `CompareAttributes` SHALL ne proposer que les opérateurs permis pour le type de l'attribut que désigne son chemin (voir `conditions`, « Conditions vérifiées contre la classe »), dans l'ordre de l'énuméré `CompareOp`. Pour un attribut à plusieurs valeurs, elle ne propose que `contient` dans une ligne `Compare`. Sans type, elle les propose tous. Pour une ligne `Compare` dont le type permet une valeur parmi (texte, entier, date, énuméré), la liste SHALL finir par l'entrée `parmi…` (`among…` en anglais).

#### Scenario: Opérateurs d'un entier
- **WHEN** dans l'éditeur, la ligne `Comparaison` d'une contrainte de `Personne` a le chemin `nombre_enfants`, et que l'on ouvre sa liste `Opérateur`
- **THEN** la liste propose `=`, `≠`, `<`, `≤`, `>`, `≥` et `parmi…`

#### Scenario: Opérateurs d'un énuméré
- **WHEN** dans l'éditeur, on ouvre la liste `Opérateur` d'une ligne `Comparaison` de chemin `situation`
- **THEN** la liste propose `=`, `≠` et `parmi…`

#### Scenario: Opérateurs d'une liste de valeurs
- **WHEN** dans l'éditeur, on ouvre la liste `Opérateur` d'une ligne `Comparaison` de chemin `tags`, une liste de textes, puis de chemin `seuils`, une liste de décimaux
- **THEN** la première propose `contient` et `parmi…`, la seconde `contient` seul

### Requirement: Opérateur seul caché
Quand le type ne permet qu'un opérateur, `=`, et pas de valeur parmi (un booléen), la ligne MUST ne pas montrer la liste `Opérateur` : l'opérateur vaut `=`, valeur par défaut de `op` d'un `Compare` et d'un `CompareAttributes` dans le métamodèle.

#### Scenario: Opérateur d'un booléen
- **WHEN** dans l'éditeur, une ligne `Comparaison` créée reçoit le chemin `contact_autorise`
- **THEN** la ligne montre `Chemin` et `Valeur`, sans liste `Opérateur`, et après Appliquer la comparaison a l'opérateur `EQ`

### Requirement: Valeur parmi depuis les opérateurs
Choisir l'entrée `parmi…` de la liste `Opérateur` d'une ligne `Compare` SHALL changer la ligne en `Valeur parmi` (classe `In`) dans la même modification du brouillon : même chemin, et la valeur de la comparaison, si elle en a une, pour première valeur.

#### Scenario: Valeur parmi depuis les opérateurs
- **WHEN** dans l'éditeur, une ligne `Comparaison` de chemin `situation` et de valeur `MARIE` reçoit l'opérateur `parmi…`
- **THEN** la ligne devient `Valeur parmi`, de chemin `situation`, dont la case `MARIE` est seule cochée

### Requirement: Opérateur remis à l'égalité
Quand le chemin d'une ligne `Compare` ou `CompareAttributes` change, et que son opérateur n'est pas permis pour le type du nouveau chemin, ou qu'il est absent, l'opérateur SHALL devenir `EQ` dans la même modification, ou `CONTAINS` pour un attribut à plusieurs valeurs. La valeur d'une ligne `Compare` MUST être gardée si elle se lit selon le nouveau type, et vidée sinon, dans la même modification.

#### Scenario: Texte remplacé par un entier
- **WHEN** dans l'éditeur, une ligne `Comparaison` de chemin `nom`, d'opérateur `contient` et de valeur `Du`, reçoit le chemin `nombre_enfants` choisi dans la boîte
- **THEN** son opérateur devient `=` et sa valeur est vidée

#### Scenario: Booléen remplacé par un énuméré
- **WHEN** dans l'éditeur, une ligne `Comparaison` de chemin `contact_autorise` et de valeur `faux` reçoit le chemin `situation`
- **THEN** sa valeur est vidée : la liste `Valeur` des littéraux n'a aucune entrée choisie

#### Scenario: Valeur encore lisible
- **WHEN** dans l'éditeur, une ligne `Comparaison` de chemin `nombre_enfants` et de valeur `2` reçoit le chemin `taille`
- **THEN** sa valeur reste `2`

#### Scenario: Texte remplacé par une liste
- **WHEN** dans l'éditeur, une ligne `Comparaison` de chemin `nom`, d'opérateur `=` et de valeur `vent`, reçoit le chemin `tags`, une liste de textes
- **THEN** son opérateur devient `contient`, et sa valeur reste `vent`

### Requirement: Valeurs d'une valeur parmi revues quand le chemin change
Quand le chemin d'une ligne `In` change, ses valeurs qui ne se lisent pas selon le type du nouveau chemin SHALL être retirées dans la même modification ; les autres MUST être gardées.

#### Scenario: Texte remplacé par un énuméré dans une valeur parmi
- **WHEN** dans l'éditeur, une ligne `Valeur parmi` de chemin `nom` et de valeurs `MARIE` et `Dupont` reçoit le chemin `situation`
- **THEN** la valeur `Dupont` est retirée, et la ligne montre les cases des littéraux, `MARIE` seule cochée

#### Scenario: Valeurs encore lisibles
- **WHEN** dans l'éditeur, une ligne `Valeur parmi` de chemin `nom` et de valeurs `2` et `deux` reçoit le chemin `nombre_enfants`
- **THEN** la valeur `deux` est retirée, et la valeur `2` reste

#### Scenario: Opérateur encore permis
- **WHEN** dans l'éditeur, une ligne `Comparaison` de chemin `nombre_enfants` et d'opérateur `<` reçoit le chemin `taille`
- **THEN** son opérateur reste `<`

### Requirement: Littéraux d'une valeur parmi
Dans une ligne `In` dont le chemin désigne un énuméré, le contenu `values` SHALL se montrer en une case à cocher par littéral de l'énuméré, dans son ordre, nommée par le nom du littéral et cochée si une valeur de la liste est ce littéral. Cocher une case SHALL ajouter la valeur, décocher la retirer ; les valeurs restent dans l'ordre des littéraux. Une valeur qui n'est le nom d'aucun littéral garde sa ligne `InValue`, après les cases. Pour un autre type, le contenu se montre en lignes `InValue`.

#### Scenario: Cases cochées
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` où une contrainte de `Personne` a la condition `In` de `situation` parmi `MARIE` et `PACSE`, et que l'on sélectionne cette contrainte
- **THEN** la ligne `Valeur parmi` montre les cases `CELIBATAIRE`, `MARIE`, `PACSE`, `DIVORCE` et `VEUF`, dont `MARIE` et `PACSE` cochées, et aucune ligne `Valeur`

#### Scenario: Cocher et décocher
- **WHEN** dans cette contrainte, on coche `CELIBATAIRE`, décoche `PACSE`, puis applique
- **THEN** la condition a pour valeurs `CELIBATAIRE` puis `MARIE`

#### Scenario: Valeur qui n'est pas un littéral
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` où une contrainte de `Personne` a la condition `In` de `situation` parmi `MARIE` et `INCONNU`
- **THEN** la ligne `Valeur parmi` montre les cases, `MARIE` cochée, puis une ligne `Valeur` de valeur `INCONNU`, qui a une erreur de compilation sur `value`

#### Scenario: Valeurs d'un entier
- **WHEN** une ligne `Valeur parmi` a le chemin `nombre_enfants` et les valeurs `1` et `2`
- **THEN** elle est suivie de deux lignes `Valeur`, chacune avec un champ de nombre, et d'un bouton `Ajouter`

### Requirement: Second attribut du même type
La boîte de choix du champ `other` d'une ligne `CompareAttributes` SHALL ne rendre choisissables que les attributs du même type que celui que désigne son `path`, un type de donnée valant son type de base. Sans type pour le `path`, elle rend choisissables les mêmes lignes que sans ce filtre.

#### Scenario: Bornes d'une propriété
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, que l'on sélectionne la contrainte `bornes` et ouvre la boîte du champ `other` de sa ligne `Comparaison d'attributs`, de chemin `lowerBound`
- **THEN** les lignes `lowerBound` et `upperBound` sont choisissables, et la ligne `name` ne l'est pas
