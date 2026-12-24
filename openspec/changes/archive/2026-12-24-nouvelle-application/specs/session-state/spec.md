## ADDED Requirements

### Requirement: État de session d'une application nouvelle ou réparée
L'état de session d'une application nouvelle SHALL être écrit à la fermeture seulement si son `app.json` a été créé. Celui d'une application en cours de réparation SHALL être restauré quand elle apparaît, et MUST NOT être écrit si elle n'est jamais apparue : le fichier d'état existant reste intact.

#### Scenario: Application nouvelle non enregistrée
- **WHEN** un dossier vide est ouvert avec état de session, puis que la fenêtre se ferme sans que rien soit enregistré
- **THEN** le dossier est toujours vide

#### Scenario: Réparation abandonnée
- **WHEN** une copie de l'annuaire qui a un état de session, et dont la classe racine a été renommée dans le modèle, est ouverte en mode design, puis fermée sans correction
- **THEN** `app.session.json` est inchangé, octet pour octet

#### Scenario: Réglages retrouvés après la réparation
- **WHEN** le même annuaire, dont l'état de session donne 200 points à la colonne `nom`, est réparé en mode design
- **THEN** la colonne `nom` de la table qui apparaît a 200 points de large
