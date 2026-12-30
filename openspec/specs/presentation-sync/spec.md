# presentation-sync Specification

## Purpose

Tenir les présentations par défaut de la configuration d'accord avec les classes du modèle édité en mode design : une présentation par classe, créée et supprimée avec elle, et remises d'accord à la demande.

## Requirements

### Requirement: Présentation créée avec le nom d'une classe
Donner son premier nom à une classe du modèle édité SHALL créer sa présentation, sans section, à la fin des présentations par défaut de la configuration, dans la même transaction. Rien n'est créé si une présentation par défaut désigne déjà la classe, si l'une d'elles, non résolue, cite déjà ce nom, ou si la configuration n'a pas d'objet `presentations`. Un jeu de présentations nommé MUST NOT recevoir de présentation.

#### Scenario: Classe ajoutée
- **WHEN** dans l'annuaire en mode design, on crée une classe, la nomme `Service`, puis applique
- **THEN** la dernière présentation par défaut désigne `Service` et n'a aucune section, la révision a augmenté de un, et la configuration n'a pas d'erreur

#### Scenario: Présentation enregistrée
- **WHEN** l'on enregistre ensuite, puis que l'on rouvre l'application
- **THEN** `app.json` a la présentation `{ "class": "Service" }`, et l'application s'ouvre sans problème

#### Scenario: Présentation qui attendait sa classe
- **WHEN** la configuration a une présentation de `Service`, qui n'existe pas, et que l'on crée cette classe
- **THEN** cette présentation la désigne, et aucune autre n'est créée

#### Scenario: Classe renommée
- **WHEN** l'on renomme `Personne` en `Individu`
- **THEN** la configuration a autant de présentations qu'avant, et celle de `Personne` désigne `Individu`

#### Scenario: Autre élément nommé
- **WHEN** l'on crée un attribut ou un énuméré, et le nomme
- **THEN** la configuration a autant de présentations qu'avant

#### Scenario: Jeu nommé
- **WHEN** l'application a un jeu `compact`, et que l'on crée la classe `Service`
- **THEN** le jeu `compact` a autant de présentations qu'avant

### Requirement: Présentation supprimée avec sa classe
Supprimer des classes du modèle, ou un objet qui les contient, SHALL supprimer dans la même transaction les présentations par défaut qui les désignent, quelle que soit la réponse sur les autres références. La boîte de confirmation SHALL dire combien de présentations seront supprimées, et SHALL NOT compter parmi les références ni ces présentations, ni ce qu'elles contiennent. Les présentations d'un jeu nommé restent des références comme les autres.

#### Scenario: Classe supprimée
- **WHEN** dans l'annuaire en mode design, on supprime la classe `Personne`, en vidant les références
- **THEN** la boîte annonçait une présentation supprimée, la configuration n'a plus que les présentations de `Racine` et de `Annuaire`, et la révision a augmenté de un

#### Scenario: Package supprimé
- **WHEN** l'on supprime le package `annuaire`
- **THEN** la boîte annonce trois présentations supprimées

#### Scenario: Présentation d'un jeu
- **WHEN** le jeu `compact` a une présentation de `Personne`, et que l'on supprime cette classe
- **THEN** la boîte nomme la présentation du jeu parmi les références

#### Scenario: Suppression annulée
- **WHEN** l'on annule dans la boîte
- **THEN** aucune présentation n'est supprimée

### Requirement: Contenu de la synchronisation des présentations
La boîte « Synchroniser les présentations » SHALL présenter trois groupes, chacun avec son nombre et la liste de ses lignes : les classes sans présentation par défaut, dans l'ordre du modèle ; les présentations par défaut en trop, qui ne désignent aucune classe ou répètent une présentation précédente ; et celles dont le nom de classe est ambigu. Les classes sont celles du modèle édité et des fichiers qu'il importe, abstraites comprises, sauf les modèles intégrés.

#### Scenario: Classe sans présentation
- **WHEN** l'annuaire en mode design n'a pas de présentation de `Racine`, et que l'on ouvre la boîte
- **THEN** le premier groupe a une ligne, `Racine`, et le second est vide

#### Scenario: Présentation sans classe
- **WHEN** une présentation désigne `Service`, qui n'existe pas
- **THEN** le second groupe a une ligne, `Service`

#### Scenario: Présentation répétée
- **WHEN** deux présentations par défaut désignent `Personne`
- **THEN** le second groupe a une ligne, `Personne`, qui est la seconde des deux

#### Scenario: Nom ambigu
- **WHEN** une présentation désigne `Site`, et que deux packages du modèle ont une classe `Site`
- **THEN** le premier groupe a les deux classes, et le troisième une ligne, `Site`, sa case décochée ; « Synchroniser » garde cette présentation, et la supprime si l'on coche la case

#### Scenario: Rien à faire
- **WHEN** chaque classe a une présentation
- **THEN** la boîte dit que les présentations sont à jour, et n'a que le bouton « Fermer »

### Requirement: Synchronisation des présentations appliquée
Chaque groupe non vide SHALL avoir une case, cochée au départ, sauf celle des noms ambigus : ces présentations ont des sections à reprendre. « Synchroniser » SHALL créer les présentations manquantes, sans section, et supprimer celles des deux autres groupes, pour les groupes cochés, en une transaction. « Annuler » et Échap SHALL ne rien changer. Ouvrir une application MUST NOT créer de présentation.

#### Scenario: Présentations manquantes créées
- **WHEN** l'annuaire n'a de présentation que pour `Personne`, et que l'on répond « Synchroniser »
- **THEN** la configuration a trois présentations, celle de `Personne` est inchangée, et la révision a augmenté de un

#### Scenario: Groupe décoché
- **WHEN** il manque une présentation et qu'une autre est en trop, que l'on décoche le second groupe, puis que l'on répond « Synchroniser »
- **THEN** la présentation manquante est créée, et celle en trop est toujours là

#### Scenario: Application ouverte
- **WHEN** l'on ouvre en mode design une application dont une classe n'a pas de présentation
- **THEN** la configuration n'est pas modifiée

### Requirement: Synchronisation des présentations applicable
L'action `SyncPresentations` SHALL s'appliquer dans la fenêtre de design seulement, quand la configuration a un objet `presentations`, que les modèles se compilent, et que le formulaire montré n'a pas de modification à appliquer. Sinon, son bouton SHALL être désactivé.

#### Scenario: Case cochée sans appliquer
- **WHEN** l'on a coché une case dans la table des classes sans appliquer
- **THEN** le bouton est désactivé, et il redevient actif après Appliquer

#### Scenario: Modèle en erreur
- **WHEN** un attribut du modèle édité est déclaré deux fois
- **THEN** le bouton est désactivé

#### Scenario: Hors de la fenêtre de design
- **WHEN** une application ordinaire cite une action `SyncPresentations` dans sa barre de menus
- **THEN** l'entrée est grisée
