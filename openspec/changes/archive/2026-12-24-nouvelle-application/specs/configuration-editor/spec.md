## MODIFIED Requirements

### Requirement: Fichier de modèle différent
Quand le fichier de `model.file` dans la configuration éditée n'est pas le modèle qu'édite la fenêtre de design, ce champ SHALL avoir une erreur qui le dit : la configuration n'est vérifiée que contre le modèle édité. Tant que le fichier du modèle édité n'a pas été créé, `model.file` SHALL choisir son nom : le modèle prend le fichier cité, s'il n'existe pas.

#### Scenario: Autre fichier
- **WHEN** l'on remplace `annuaire.model.json` par `autre.model.json` dans le formulaire de l'application, et que l'on applique
- **THEN** le champ du fichier a une erreur, qui cite `autre.model.json`

#### Scenario: Nom du modèle à créer
- **WHEN** dans le dossier vide `stock` en mode design, on remplace `stock.model.json` par `articles.model.json`, applique, puis enregistre
- **THEN** le champ n'a pas d'erreur, et le dossier contient `app.json` et `articles.model.json`, sans `stock.model.json`

#### Scenario: Nom d'un fichier existant
- **WHEN** dans la même situation, `articles.model.json` existe déjà dans le dossier
- **THEN** le champ du fichier a une erreur, qui cite `articles.model.json`

### Requirement: Configuration enregistrée avec les modèles
La source `application` SHALL compter avec les modèles pour les modifications non enregistrées de la fenêtre de design : titre, boîte de fermeture, Enregistrer. Enregistrer SHALL n'écrire que les fichiers modifiés et les fichiers à créer (voir `new-application` et `configuration-preview`). « Fichier > Recharger la configuration » SHALL relire `app.json`, comme « Recharger le modèle » relit le modèle. Si l'on enregistre d'abord, le modèle et la configuration SHALL être écrits tous les deux s'ils sont modifiés : la configuration nomme des éléments du modèle.

#### Scenario: Classe renommée, puis configuration rechargée
- **WHEN** dans une copie de l'annuaire en mode design, on renomme la classe `Personne` en `Individu`, applique, puis recharge la configuration en répondant Enregistrer
- **THEN** `annuaire.model.json` et `app.json` sont écrits, et l'annuaire se rouvre sans erreur

#### Scenario: Configuration modifiée seule
- **WHEN** dans une copie de l'annuaire en mode design, on modifie la largeur d'une colonne, applique, puis enregistre
- **THEN** `app.json` est écrit, `annuaire.model.json` et `personnes.json` ne le sont pas, et aucune boîte ne s'est ouverte

#### Scenario: Sortie avec une configuration modifiée
- **WHEN** la configuration est modifiée et appliquée, puis que la bascule du mode design est déclenchée
- **THEN** la boîte « Modifications non enregistrées » s'ouvre dans la fenêtre de design

#### Scenario: Configuration relue à l'identique
- **WHEN** la configuration est modifiée, enregistrée, puis que l'on sort du mode design et y rentre
- **THEN** la fenêtre de design montre la configuration enregistrée, sans modification ni problème
