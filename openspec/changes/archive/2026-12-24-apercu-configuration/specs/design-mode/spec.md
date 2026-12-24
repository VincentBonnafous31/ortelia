## MODIFIED Requirements

### Requirement: Fermeture de la fenêtre de design
La demande de fermeture de la fenêtre de design (sa croix) SHALL faire sortir du mode design, comme l'action `ToggleDesign`. Si les modèles de l'application de design ont des modifications non enregistrées, la sortie SHALL d'abord montrer la boîte « Modifications non enregistrées » de l'application de design : Enregistrer écrit les modèles puis sort du mode design, Ne pas enregistrer abandonne leurs modifications et sort, Annuler reste en mode design. Après Ne pas enregistrer, l'application SHALL revenir au modèle et à la configuration des fichiers, avec les modifications de ses données. Si l'application ne peut pas suivre ces fichiers (le modèle ou `app.json` n'est plus valide), elle SHALL garder son dernier état valide, et un avertissement de la barre d'état SHALL le dire.

#### Scenario: Croix de la fenêtre de design
- **WHEN** l'annuaire est en mode design, sans modification de ses modèles, et que la fermeture de la fenêtre de design est demandée
- **THEN** la présentation ne tient plus d'application de design, et l'application reste ouverte

#### Scenario: Modèle modifié puis annulé
- **WHEN** dans la fenêtre de design, une classe est renommée et appliquée, puis la bascule est déclenchée, et qu'on répond Annuler
- **THEN** l'annuaire reste en mode design, et la classe garde son nouveau nom, non enregistré

#### Scenario: Modèle modifié puis abandonné
- **WHEN** la même modification est faite, la bascule déclenchée, et qu'on répond Ne pas enregistrer
- **THEN** l'annuaire sort du mode design, et `annuaire.model.json` n'a pas changé

#### Scenario: Retour au modèle du fichier
- **WHEN** un attribut est ajouté sans enregistrer le modèle, que le prénom de `Dupont` devient `Anne` et est appliqué, puis qu'on sort du mode design en répondant Ne pas enregistrer
- **THEN** le modèle de l'application n'a plus cet attribut, le prénom est `Anne`, et l'annuaire a des modifications non enregistrées

#### Scenario: Modèle enregistré que `app.json` ne suit pas
- **WHEN** dans l'annuaire en mode design, `prenom` est renommé `prenoms`, le modèle enregistré, puis qu'on sort du mode design
- **THEN** l'annuaire montre toujours les prénoms, et un avertissement dit que l'application ne suit pas les fichiers enregistrés

#### Scenario: Attribut supprimé puis abandonné
- **WHEN** un attribut qui a des valeurs, qu'`app.json` ne cite pas, est supprimé, puis qu'on sort du mode design en répondant Ne pas enregistrer
- **THEN** ses valeurs sont de nouveau dans l'application, qui n'a pas de modification non enregistrée

#### Scenario: Retour à la configuration du fichier
- **WHEN** dans l'annuaire en mode design, la largeur de la colonne `nom` passe de 140 à 220 et est appliquée, puis qu'on sort du mode design en répondant Ne pas enregistrer
- **THEN** la colonne `nom` a de nouveau 140 points de large, et `app.json` n'a pas changé

### Requirement: Données modifiables en mode design
En mode design, l'application SHALL rester utilisable comme hors du mode design : sélection, formulaire, actions, Enregistrer. Elle SHALL suivre les modifications des modèles et de la configuration sans être rouverte (voir `model-preview` et `configuration-preview`).

#### Scenario: Personne modifiée en mode design
- **WHEN** l'annuaire est en mode design, que le prénom de `Dupont` est modifié et appliqué dans la fenêtre principale, puis enregistré par Ctrl+S dans la fenêtre principale
- **THEN** `personnes.json` contient le nouveau prénom, et les modèles de la fenêtre de design ne sont pas écrits
