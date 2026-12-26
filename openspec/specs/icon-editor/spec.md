# icon-editor Specification

## Purpose

Régler les icônes d'une application en un seul endroit de la fenêtre de design : un nœud de l'arbre, dont le formulaire montre les icônes et leur image dans une table.

## Requirements

### Requirement: Nœud des icônes
Sous « Application », l'arbre SHALL avoir un seul nœud pour les icônes, « Icônes » en français et « Icons » en anglais, sans enfant, après « Libellés ». Il SHALL être là même si l'application ne déclare aucune icône.

#### Scenario: Nœud de l'annuaire
- **WHEN** l'annuaire est en mode design
- **THEN** l'arbre a un nœud `Icônes`, sans triangle, entre `Libellés` et la source, et aucun nœud pour les icônes `annuaire` et `personne`

#### Scenario: Application neuve
- **WHEN** une application neuve entre en mode design
- **THEN** l'arbre a le nœud `Icônes`, dont la table est vide

### Requirement: Table des icônes
Le formulaire de ce nœud SHALL montrer les icônes en table, une ligne par icône : son image, son identifiant, puis son fichier, avec le bouton de la boîte d'images. La table SHALL avoir un filtre, et se trier par ses en-têtes.

#### Scenario: Icônes de l'annuaire
- **WHEN** l'on sélectionne le nœud `Icônes` de l'annuaire
- **THEN** la table a deux lignes, `annuaire` et `personne`, chacune avec l'image de son fichier, et les colonnes `Identifiant` et `Fichier`

#### Scenario: Filtre
- **WHEN** l'on tape `pers` dans le filtre
- **THEN** seule la ligne `personne` reste

#### Scenario: Fichier absent
- **WHEN** le fichier d'une icône n'existe pas
- **THEN** sa ligne montre l'icône générique, et sa cellule `Fichier` est en erreur

### Requirement: Icône ajoutée ou retirée
La table SHALL permettre d'ajouter une icône et de retirer celle de la ligne sélectionnée. Rien ne change dans la configuration avant Appliquer. Une icône retirée que la configuration cite encore SHALL laisser une erreur à chaque endroit qui la cite, avec son identifiant. Son fichier MUST NOT être supprimé du disque.

#### Scenario: Icône de la bibliothèque ajoutée
- **WHEN** dans une copie de l'annuaire, on ajoute une ligne, choisit `usine` dans la bibliothèque depuis sa cellule `Fichier`, puis applique
- **THEN** la configuration a une icône `usine`, de fichier `icons/usine.svg`, avec le seul avertissement d'une icône inutilisée

#### Scenario: Icône citée retirée
- **WHEN** l'on retire l'icône `personne`, puis que l'on applique
- **THEN** la section icône de `Personne` est en erreur, avec un message qui cite `personne`, et `icons/personne.svg` existe toujours

#### Scenario: Annuler
- **WHEN** l'on retire une icône, puis que l'on clique sur « Annuler »
- **THEN** la table a de nouveau sa ligne, et la configuration n'a pas changé

### Requirement: Icône renommée
Renommer une icône dans la table SHALL garder tout ce qui la cite : à l'enregistrement, chaque section et chaque colonne qui la montre écrit son nouvel identifiant.

#### Scenario: Icône d'une classe renommée
- **WHEN** l'icône `personne` devient `individu`, que l'on applique puis enregistre
- **THEN** la présentation de `Personne` a pour icône par défaut `individu` dans `app.json`, et la fenêtre principale montre la même image

### Requirement: Problème d'une icône montré
Choisir le problème d'une icône dans la table des problèmes SHALL sélectionner le nœud des icônes et montrer la ligne de cette icône.

#### Scenario: Icône inutilisée
- **WHEN** l'on clique, dans la table des problèmes, sur l'avertissement de l'icône `usine`, que rien ne cite
- **THEN** l'arbre sélectionne `Icônes`, et la ligne `usine` est sélectionnée et visible
