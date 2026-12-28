## MODIFIED Requirements

### Requirement: Menu contextuel élagué
Un menu contextuel SHALL montrer seulement les entrées dont l'action s'applique à la sélection. Un sous-menu sans entrée montrée SHALL disparaître, et un séparateur en tête, en fin ou à la suite d'un autre SHALL être retiré. Un menu sans entrée montrée SHALL NOT s'ouvrir.

#### Scenario: Classe dans l'éditeur
- **WHEN** dans l'éditeur de modèles, on fait un clic droit sur la ligne de la classe `Personne`
- **THEN** le menu a les entrées `Nouvel attribut`, `Nouvelle référence` et `Nouvelle contrainte`, puis un séparateur, puis `Supprimer`

#### Scenario: Littéral dans l'éditeur
- **WHEN** dans l'éditeur de modèles, on fait un clic droit sur la ligne d'un littéral
- **THEN** le menu a la seule entrée `Supprimer`, sans sous-menu ni séparateur

#### Scenario: Type de base dans l'éditeur
- **WHEN** dans l'éditeur de modèles, on fait un clic droit sur la ligne d'un type de base, d'une source en lecture seule
- **THEN** aucun menu ne s'ouvre

### Requirement: Interactions des menus traduites en intentions
L'interface SHALL traduire le choix d'une entrée de la barre de menus, d'un sous-menu ou d'un bouton déroulant en demande de son action, puis fermer le menu. Elle SHALL NOT exécuter l'action elle-même.

#### Scenario: Quitter dans la barre
- **WHEN** dans un test sans écran de l'annuaire, on ouvre `Fichier` et qu'on clique sur `Quitter`
- **THEN** l'interface émet la demande de fermeture, et le menu se ferme

#### Scenario: Entrée d'un sous-menu contextuel
- **WHEN** dans un test sans écran d'un éditeur de modèles d'essai, dont le menu contextuel range `nouvel-attribut` dans un sous-menu, on fait un clic droit sur la ligne de la classe `Personne`, qu'on ouvre ce sous-menu et qu'on clique sur `Nouvel attribut`
- **THEN** l'interface émet une demande de l'action `nouvel-attribut` pour la vue `arbre`, et le menu se ferme
