# Spec Delta

## MODIFIED Requirements

### Requirement: Clés inconnues ignorées
Les clés inconnues du fichier d'état SHALL être ignorées, à tous les niveaux, pour qu'un fichier écrit par une version plus récente d'Ortelia, qui enregistre davantage, garde ce que la version courante comprend.

#### Scenario: Clé inconnue
- **WHEN** le fichier d'état de l'annuaire contient, en plus d'un état valide, une clé `theme` à la racine et une clé `split` dans la vue `personnes`
- **THEN** l'état valide est restauré

## ADDED Requirements

### Requirement: Langue choisie enregistrée
L'état de session SHALL contenir la langue courante, par son code, si l'utilisateur l'a choisie : par le menu de la langue pendant la session, ou par l'état restauré à l'ouverture. Une langue venue du système ou de la première de `languages` SHALL NOT être enregistrée, pour que l'application suive le système tant que l'utilisateur n'a rien choisi.

#### Scenario: Langue choisie
- **WHEN** l'annuaire est ouvert en français, puis que la présentation reçoit l'intention de passer à `en`
- **THEN** l'état de session donne la langue `en`

#### Scenario: Retour à la langue de départ
- **WHEN** l'annuaire est ouvert en français, sans langue enregistrée, puis que la présentation reçoit l'intention de passer à `en`, puis à `fr`
- **THEN** l'état de session donne la langue `fr`, que l'utilisateur a choisie

#### Scenario: Langue jamais choisie
- **WHEN** une copie de l'annuaire est ouverte avec état de session, sans fichier d'état, avec la langue du système `en-US`, puis fermée
- **THEN** le fichier d'état ne contient pas de clé `language`

#### Scenario: Langue choisie gardée d'une session à l'autre
- **WHEN** l'état de session d'une copie de l'annuaire enregistre `en`, et que l'annuaire est ouvert avec état de session, puis fermé sans changer de langue
- **THEN** le fichier d'état donne toujours la langue `en`

### Requirement: Langue restaurée à l'ouverture
À l'ouverture d'une application avec état de session, la langue enregistrée SHALL devenir la langue courante si `languages` la contient, avant que les vues soient construites : aucun libellé n'est cherché dans une autre langue. Une langue que `languages` ne contient plus SHALL être ignorée, sans avertissement à l'écran, et SHALL NOT être gardée dans l'état de session.

#### Scenario: Langue retrouvée
- **WHEN** une copie de l'annuaire est ouverte avec état de session, passe à `en`, est fermée, puis rouverte avec état de session
- **THEN** la langue courante est `en`, et l'en-tête de la colonne `nom` est `Last name` dès l'ouverture

#### Scenario: Libellés manquants de la langue retrouvée seulement
- **WHEN** l'état de session d'une copie de l'annuaire enregistre `en`, que la clé `Personne.prenom` manque en français, et que l'annuaire est ouvert avec état de session
- **THEN** il n'y a aucun avertissement de libellé manquant, et le journal n'en contient aucun pour `fr`

#### Scenario: Langue qui n'est plus proposée
- **WHEN** l'état enregistré de l'annuaire donne la langue `de`, et qu'il est ouvert avec état de session et la langue du système `en-US`
- **THEN** la langue courante est `en`, le reste de l'état est restauré, et l'état de session calculé ensuite ne donne aucune langue
