# Spec Delta

## MODIFIED Requirements

### Requirement: Barre d'état des avertissements
S'il y a des avertissements (configuration, libellés) ou des erreurs de validation, la fenêtre SHALL afficher en bas une barre d'état qui donne le nombre d'avertissements, s'il y en a, puis le nombre d'erreurs de validation, s'il y en a, à jour à chaque révision du document. Un clic sur le nombre d'avertissements SHALL ouvrir une boîte modale qui les liste, avec un bouton « Fermer ». Sans avertissement ni erreur de validation, la barre d'état n'est pas affichée.

#### Scenario: Libellés manquants
- **WHEN** l'annuaire est ouvert avec deux libellés manquants et aucun autre avertissement
- **THEN** la barre d'état indique 2 avertissements, et un clic ouvre la liste des deux clés

#### Scenario: Aucun avertissement
- **WHEN** l'application `examples/annuaire` est affichée
- **THEN** il n'y a pas de barre d'état

#### Scenario: Erreur apparue en session
- **WHEN** dans l'application `examples/annuaire` affichée, on exécute l'action `ajouter-personne`
- **THEN** la barre d'état indique 1 erreur de validation, et aucun avertissement

#### Scenario: Erreur corrigée
- **WHEN** ensuite on saisit un nom pour la personne créée et applique
- **THEN** la barre d'état n'est plus affichée

## ADDED Requirements

### Requirement: Boîte des erreurs de validation
Un clic sur le nombre d'erreurs de validation SHALL ouvrir une boîte modale « Erreurs de validation » qui liste les problèmes du document, dans leur ordre, une ligne par problème : le libellé de l'objet (celui de sa classe s'il est vide), le libellé de la propriété et le message, dans la langue courante. Au plus 100 lignes, puis le nombre des autres. La boîte a un bouton « Fermer ».

#### Scenario: Personne sans nom
- **WHEN** l'annuaire est ouvert depuis une copie dont une personne n'a pas de `nom`, en français, et que l'on clique sur le nombre d'erreurs de validation
- **THEN** la boîte « Erreurs de validation » contient une ligne qui commence par `Personne`, libellé de la classe, et cite la propriété `Nom`

#### Scenario: Problèmes nombreux
- **WHEN** l'annuaire est ouvert depuis une copie dont 105 personnes n'ont pas de `nom`, et que l'on ouvre la boîte
- **THEN** elle liste 100 problèmes, puis indique qu'il y en a 5 autres

#### Scenario: Boîte affichée
- **WHEN** dans un test sans écran de l'application egui complète, l'annuaire a une erreur de validation et l'on clique sur son nombre dans la barre d'état
- **THEN** l'interface émet l'intention d'ouvrir la boîte, qui est affichée à l'image suivante, et « Fermer » la ferme
