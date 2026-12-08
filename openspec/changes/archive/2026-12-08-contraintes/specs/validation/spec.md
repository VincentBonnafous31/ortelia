## MODIFIED Requirements

### Requirement: Forme d'un problème
Chaque problème SHALL donner son objet, sa propriété (facultative), sa position dans une liste, son genre de règle, sa sévérité (`ERROR`, `WARNING` ou `INFO`) et un message par identifiant et paramètres, rendu dans la langue courante à l'affichage. Les problèmes SHALL être rangés dans l'ordre du document (parcours en profondeur depuis la racine), puis dans l'ordre des propriétés de la classe, les contraintes après les règles intégrées.

#### Scenario: Ordre du document
- **WHEN** dans une copie de l'annuaire, la troisième puis la première personne n'ont pas de `nom`
- **THEN** le problème de la première personne vient avant celui de la troisième

#### Scenario: Message dans la langue courante
- **WHEN** la validation signale le `nom` absent d'une personne, puis la langue courante passe de `fr` à `en`
- **THEN** le même problème est rendu en français, puis en anglais, sans nouvelle validation

#### Scenario: Règle intégrée avant une contrainte
- **WHEN** dans l'éditeur, une classe a un nom invalide et pour super-classe elle-même
- **THEN** son problème de motif sur `name` vient avant son problème `cycleHeritage`

### Requirement: Validation de la copie de travail
Les règles propres à un objet (valeur obligatoire, facettes) et les contraintes sans condition `Unique` SHALL être évaluées aussi sur la copie de travail d'un formulaire, avec les valeurs et les cibles qu'Appliquer écrirait. Les problèmes d'une propriété montrée par le formulaire, et ceux de l'objet sans propriété, SHALL être ceux de la copie pour ces règles, et ceux du document pour les autres (identifiant en double, référence non résolue, contraintes avec une condition `Unique`).

#### Scenario: Nom vidé sans appliquer
- **WHEN** la vue `proprietes` de l'annuaire montre `Dupont`, et que l'on vide le champ `nom` sans appliquer
- **THEN** le champ `nom` a un problème de valeur obligatoire, et la validation du document n'en donne aucun

#### Scenario: Nom corrigé sans appliquer
- **WHEN** dans l'éditeur, la classe `2Personne` a un problème de motif, et que l'on saisit `Personne` dans le champ `name` sans appliquer
- **THEN** le champ `name` n'a plus de problème, et la validation du document a toujours celui de la classe

#### Scenario: Super-classe choisie sans appliquer
- **WHEN** dans l'éditeur, la vue `proprietes` montre la classe `Personne`, et que l'on choisit `Personne` dans la liste `superClass` sans appliquer
- **THEN** le champ `superClass` donne le problème `cycleHeritage`, et la validation du document n'en donne aucun
