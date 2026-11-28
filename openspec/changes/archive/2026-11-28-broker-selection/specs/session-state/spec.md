# Spec Delta

## ADDED Requirements

### Requirement: Sélection non enregistrée
L'état de session MUST NOT contenir la sélection des tables : les identifiants internes des objets ne durent que le temps d'une session. À l'ouverture, aucune ligne n'est sélectionnée et aucun formulaire ne montre d'objet, même avec un état de session.

#### Scenario: Sélection à la fermeture
- **WHEN** dans une copie de l'annuaire, `Dupont` est sélectionné dans la table `personnes`, puis l'état de session est enregistré, et l'application rouverte avec lui
- **THEN** le fichier d'état ne contient aucune trace de la sélection, et, après la réouverture, rien n'est sélectionné et la vue `proprietes` ne montre aucun objet
