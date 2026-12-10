## MODIFIED Requirements

### Requirement: Validation de la copie de travail
Les règles propres à un objet (valeur obligatoire, facettes) et les contraintes sans condition `Unique` SHALL être évaluées aussi sur la copie de travail d'un formulaire, telle qu'Appliquer l'écrirait, pour l'objet montré et les objets de ses contenus (voir `form-contents`). Les problèmes montrés par le formulaire SHALL être ceux de la copie pour ces règles, et ceux du document pour les autres (identifiant en double, référence non résolue, contraintes avec une condition `Unique`).

#### Scenario: Nom vidé sans appliquer
- **WHEN** la vue `proprietes` de l'annuaire montre `Dupont`, et que l'on vide le champ `nom` sans appliquer
- **THEN** le champ `nom` a un problème de valeur obligatoire, et la validation du document n'en donne aucun

#### Scenario: Nom corrigé sans appliquer
- **WHEN** dans l'éditeur, la classe `2Personne` a un problème de motif, et que l'on saisit `Personne` dans le champ `name` sans appliquer
- **THEN** le champ `name` n'a plus de problème, et la validation du document a toujours celui de la classe

#### Scenario: Super-classe choisie sans appliquer
- **WHEN** dans l'éditeur, la vue `proprietes` montre la classe `Personne`, et que l'on choisit `Personne` dans la liste `superClass` sans appliquer
- **THEN** le champ `superClass` donne le problème `cycleHeritage`, et la validation du document n'en donne aucun

#### Scenario: Objet d'un contenu
- **WHEN** dans l'éditeur, la contrainte `cycleHeritage` du métamodèle est montrée, et que l'on change la classe de sa condition `Cycle` en `Comparaison` sans appliquer
- **THEN** le champ `Valeur` de la ligne `Comparaison` a un problème de valeur obligatoire, et la validation du document n'en donne aucun

