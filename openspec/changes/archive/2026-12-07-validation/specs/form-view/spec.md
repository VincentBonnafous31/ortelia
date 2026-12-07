# Spec Delta

## ADDED Requirements

### Requirement: Problèmes de l'objet montré dans le bandeau
Le bandeau d'un formulaire SHALL donner le nombre de problèmes de l'objet montré, s'il en a, et leur liste, une ligne par problème (libellé de la propriété et message, dans la langue courante). Ce sont les problèmes de la copie de travail pour les règles propres à l'objet, et ceux du document pour les autres (voir `validation`). L'icône du bandeau SHALL porter la marque d'erreur quand le document a un problème de sévérité `ERROR` sur l'objet.

#### Scenario: Personne créée
- **WHEN** dans l'annuaire, on exécute l'action `ajouter-personne`, et que la vue `proprietes` montre la personne créée
- **THEN** son bandeau donne 1 problème, dont la ligne cite la propriété `Nom`, et son icône porte la marque d'erreur

#### Scenario: Nom saisi sans appliquer
- **WHEN** ensuite on saisit `Durand` dans le champ `nom`, sans appliquer
- **THEN** le bandeau ne donne plus de problème, et son icône porte toujours la marque d'erreur, jusqu'à Appliquer

#### Scenario: Objet sans problème
- **WHEN** la vue `proprietes` de l'annuaire montre la personne `Dupont`
- **THEN** son bandeau ne donne aucun problème, et son icône n'a pas de marque

### Requirement: Champ en erreur
Chaque champ d'un formulaire SHALL donner les problèmes de sa propriété pour l'objet montré, comme le bandeau, avec leur sévérité la plus grave. Un champ sans problème n'en donne aucun.

#### Scenario: Nom vidé
- **WHEN** la vue `proprietes` de l'annuaire montre `Dupont`, et que l'on vide le champ `nom` sans appliquer
- **THEN** le champ `nom` donne un problème de sévérité `ERROR`, et le champ `prenom` aucun

#### Scenario: Liste d'une référence non résolue
- **WHEN** dans l'éditeur, sur une copie de `examples` où la référence `personnes` a le type `Personnes`, la vue `proprietes` montre cette référence
- **THEN** le champ `type` donne le problème de la référence non résolue

### Requirement: Affichage des problèmes du formulaire
L'interface SHALL dessiner le nombre de problèmes du bandeau après son libellé, sur la même ligne, avec leur liste en infobulle, et la marque d'erreur dans le coin bas gauche de l'icône du bandeau. Elle SHALL encadrer un champ qui a des problèmes de la couleur de sa sévérité (rouge pour `ERROR`), avec la liste de ses problèmes en infobulle. Elle SHALL NOT calculer les problèmes.

#### Scenario: Champ encadré
- **WHEN** dans un test sans écran, la vue `proprietes` de l'annuaire montre la personne créée par `ajouter-personne`
- **THEN** le bandeau contient le texte `✖ 1 erreur` après le libellé, et le champ `nom` est dessiné avec un cadre rouge, que le champ `prenom` n'a pas
