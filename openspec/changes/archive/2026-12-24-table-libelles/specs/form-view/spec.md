## MODIFIED Requirements

### Requirement: Référence simple en liste
La liste déroulante (`ComboBox`) d'une référence non contenante simple SHALL montrer, fermée, l'icône et le libellé de la cible dans la copie de travail, calculés comme dans l'arbre, avec les valeurs du document. Une cible dont la classe a des noms qualifiés (clé `qualified`, voir `metamodel`) SHALL être nommée par le nom que la référence écrit (`Personne.nom`), dans la liste fermée comme dans ses entrées, car son libellé ne dit pas où elle se trouve. Pour une référence non résolue, elle SHALL montrer l'identifiant gardé suivi de « (introuvable) » dans la langue courante, sans icône. Pour une référence vide, ou sans objet montré, la liste SHALL être vide.

#### Scenario: Type d'un attribut
- **WHEN** l'éditeur de modèles montre l'attribut `taille` de `Personne`, la langue courante étant `fr`
- **THEN** la liste du champ `Type` montre l'icône `type-de-base` et le libellé `Type de base : Float`

#### Scenario: Super-classe vide
- **WHEN** l'éditeur de modèles montre la classe `Personne`
- **THEN** la liste du champ `Super-classe` est vide

#### Scenario: Référence non résolue
- **WHEN** après la suppression de la classe `Personne`, l'éditeur de modèles montre la référence `personnes` d'`Annuaire`, la langue courante étant `fr`
- **THEN** la liste du champ `Type` montre `Personne (introuvable)`, sans icône ; en anglais, `Personne (not found)`

#### Scenario: Attribut désigné par un libellé
- **WHEN** dans l'annuaire en mode design, le formulaire des libellés montre le libellé de l'attribut `nom` de `Personne`
- **THEN** la liste de son champ `Libellé` montre l'icône d'un attribut et `Personne.nom`, non `Attribut nom : String`
