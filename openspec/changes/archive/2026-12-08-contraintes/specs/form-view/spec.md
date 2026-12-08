## MODIFIED Requirements

### Requirement: Problèmes de l'objet montré dans le bandeau
Le bandeau d'un formulaire SHALL donner les nombres de problèmes de l'objet montré par sévérité, et leur liste : par problème, le libellé de sa propriété, s'il en a une, et son message. Ce sont ceux de la copie de travail pour les règles évaluées sur elle, et du document pour les autres (voir `validation`). L'icône du bandeau SHALL porter la marque de la sévérité la plus grave des problèmes du document sur l'objet.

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

#### Scenario: Problème sans propriété
- **WHEN** une contrainte `WARNING` sans `feature` de `Personne`, de message `contrainte.prenom-conseille`, n'est pas respectée par la personne montrée
- **THEN** la ligne de son problème dans le bandeau est le seul libellé de `contrainte.prenom-conseille`

### Requirement: Champ en erreur
Chaque champ d'un formulaire SHALL donner les problèmes de sa propriété pour l'objet montré, comme le bandeau, avec leur sévérité la plus grave. Un champ sans problème n'en donne aucun. Un problème sans propriété n'est donné par aucun champ.

#### Scenario: Nom vidé
- **WHEN** la vue `proprietes` de l'annuaire montre `Dupont`, et que l'on vide le champ `nom` sans appliquer
- **THEN** le champ `nom` donne un problème de sévérité `ERROR`, et le champ `prenom` aucun

#### Scenario: Liste d'une référence non résolue
- **WHEN** dans l'éditeur, sur une copie de `examples` où la référence `personnes` a le type `Personnes`, la vue `proprietes` montre cette référence
- **THEN** le champ `type` donne le problème de la référence non résolue

#### Scenario: Avertissement d'une contrainte
- **WHEN** dans l'éditeur, la vue `proprietes` montre l'attribut `prenom` de `Personne`, identifiant sans borne inférieure
- **THEN** le champ `lowerBound` donne le problème `identifiantObligatoire`, de sévérité `WARNING`

### Requirement: Affichage des problèmes du formulaire
L'interface SHALL dessiner les nombres de problèmes du bandeau après son libellé, sur la même ligne, avec leur liste en infobulle, et la marque de la sévérité la plus grave dans le coin bas gauche de l'icône du bandeau. Elle SHALL encadrer un champ qui a des problèmes de la couleur de sa sévérité la plus grave (couleur d'erreur du thème pour `ERROR`, d'avertissement pour `WARNING`, d'information pour `INFO`), avec la liste de ses problèmes en infobulle. Elle SHALL NOT calculer les problèmes.

#### Scenario: Champ encadré
- **WHEN** dans un test sans écran, la vue `proprietes` de l'annuaire montre la personne créée par `ajouter-personne`
- **THEN** le bandeau contient le texte `✖ 1 erreur` après le libellé, et le champ `nom` est dessiné avec un cadre rouge, que le champ `prenom` n'a pas

#### Scenario: Champ d'un avertissement
- **WHEN** dans un test sans écran de l'éditeur, la vue `proprietes` montre l'attribut `prenom` de `Personne`, identifiant sans borne inférieure
- **THEN** le bandeau contient le texte `⚠ 1 avertissement`, et l'infobulle du champ `lowerBound` donne le message de la contrainte `identifiantObligatoire`
