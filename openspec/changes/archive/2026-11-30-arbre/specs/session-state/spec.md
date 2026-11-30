# Spec Delta

## MODIFIED Requirements

### Requirement: Enregistrement à la fermeture
À la fermeture de la fenêtre principale, l'état de session de l'application ouverte SHALL être écrit dans son fichier d'état. Rien n'est écrit pour une application qui n'a pas pu être ouverte, ni pour une application ouverte sans état de session (tests, captures d'images). `app.json` SHALL NOT être modifié.

#### Scenario: Fermeture puis réouverture
- **WHEN** l'annuaire, copié dans un dossier temporaire, est ouvert dans l'interface avec état de session, qu'on élargit `nom` à 200 points et trie par `prenom`, que la fenêtre se ferme, puis que l'annuaire est rouvert avec état de session
- **THEN** la colonne `nom` a 200 points de large et la table est triée par `prenom` croissant

#### Scenario: Séparation retrouvée
- **WHEN** l'annuaire, copié dans un dossier temporaire, est ouvert dans l'interface avec état de session, dans une fenêtre de 1000 points de large, qu'on glisse la séparation entre la table et le formulaire de 80 points vers la gauche, que la fenêtre se ferme, puis que l'annuaire est rouvert avec état de session dans l'interface
- **THEN** la première part du split `principal` vaut environ 0,55, et la table occupe environ 440 points de large

#### Scenario: Application qui ne s'ouvre pas
- **WHEN** la fenêtre d'une application dont l'ouverture a échoué se ferme
- **THEN** aucun fichier n'est écrit dans le dossier de l'application

#### Scenario: `app.json` intact
- **WHEN** l'annuaire, copié dans un dossier temporaire, est ouvert avec état de session, que sa disposition est modifiée puis son état enregistré
- **THEN** le contenu de son `app.json` est inchangé, octet pour octet

## ADDED Requirements

### Requirement: Arbre non enregistré
L'état de session MUST NOT contenir les nœuds dépliés ni la sélection d'un arbre : les identifiants internes des objets ne durent que le temps d'une session. À l'ouverture, un arbre SHALL avoir les niveaux dépliés que déclare `app.json`, et aucune sélection, même avec un état de session.

#### Scenario: Arbre modifié à la fermeture
- **WHEN** dans une copie de l'annuaire, on replie l'annuaire dans l'arbre, puis on y sélectionne `Racine`, que l'état de session est enregistré, et l'application rouverte avec lui
- **THEN** le fichier d'état ne contient aucune trace de la vue `arbre`, et, après la réouverture, l'annuaire est déplié et rien n'est sélectionné dans l'arbre
