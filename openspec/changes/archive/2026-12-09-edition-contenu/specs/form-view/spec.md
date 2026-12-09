## MODIFIED Requirements

### Requirement: Problèmes de l'objet montré dans le bandeau
Le bandeau d'un formulaire SHALL donner les nombres de problèmes de l'objet montré par sévérité, et leur liste : par problème, les libellés de ses propriétés, s'il en a, séparés par `, `, et son message. Ce sont ceux de la copie de travail pour les règles évaluées sur elle, et du document pour les autres (voir `validation`). L'icône du bandeau SHALL porter la marque de la sévérité la plus grave des problèmes du document sur l'objet.

#### Scenario: Personne créée
- **WHEN** dans l'annuaire, on exécute l'action `ajouter-personne`, et que la vue `proprietes` montre la personne créée
- **THEN** son bandeau donne 1 problème, dont la ligne cite la propriété `Nom`, et son icône porte la marque d'erreur

#### Scenario: Nom saisi sans appliquer
- **WHEN** ensuite on saisit `Durand` dans le champ `nom`, sans appliquer
- **THEN** le bandeau ne donne plus de problème, et son icône porte toujours la marque d'erreur, jusqu'à Appliquer

#### Scenario: Objet sans problème
- **WHEN** la vue `proprietes` de l'annuaire montre la personne `Dupont`
- **THEN** son bandeau ne donne aucun problème, et son icône n'a pas de marque

#### Scenario: Erreur et avertissement
- **WHEN** dans l'éditeur, l'attribut `prenom` de `Personne` est un identifiant sans borne inférieure, renommé `2prenom`, appliqué, et montré par la vue `proprietes`
- **THEN** son bandeau donne 1 erreur et 1 avertissement, et son icône porte la marque d'erreur

#### Scenario: Problème sur deux propriétés
- **WHEN** dans l'éditeur, la vue `proprietes` montre un attribut de borne inférieure 3 et de borne supérieure 2
- **THEN** son bandeau donne 1 erreur, dont la ligne commence par `Borne inférieure, Borne supérieure : `

#### Scenario: Problème sans propriété
- **WHEN** une contrainte `WARNING` de `Personne` dont la condition est une `InstanceOf` sans chemin, de message `contrainte.prenom-conseille`, n'est pas respectée par la personne montrée
- **THEN** la ligne de son problème dans le bandeau est le seul libellé de `contrainte.prenom-conseille`

### Requirement: Champ en erreur
Chaque champ d'un formulaire SHALL donner les problèmes de l'objet montré dont sa propriété fait partie, comme le bandeau, avec leur sévérité la plus grave : le problème d'une contrainte est donné par le champ de chacune de ses propriétés. Un champ sans problème n'en donne aucun. Un problème sans propriété n'est donné par aucun champ.

#### Scenario: Nom vidé
- **WHEN** la vue `proprietes` de l'annuaire montre `Dupont`, et que l'on vide le champ `nom` sans appliquer
- **THEN** le champ `nom` donne un problème de sévérité `ERROR`, et le champ `prenom` aucun

#### Scenario: Liste d'une référence non résolue
- **WHEN** dans l'éditeur, sur une copie de `examples` où la référence `personnes` a le type `Personnes`, la vue `proprietes` montre cette référence
- **THEN** le champ `type` donne le problème de la référence non résolue

#### Scenario: Avertissement d'une contrainte
- **WHEN** dans l'éditeur, la vue `proprietes` montre l'attribut `prenom` de `Personne`, identifiant sans borne inférieure
- **THEN** les champs `lowerBound` et `identifier` donnent chacun le problème `identifiantObligatoire`, de sévérité `WARNING`

#### Scenario: Bornes inversées
- **WHEN** dans l'éditeur, la vue `proprietes` montre la référence `personnes`, et que l'on saisit 3 dans `lowerBound` et 2 dans `upperBound` sans appliquer
- **THEN** les champs `lowerBound` et `upperBound` donnent chacun le problème `bornes`
