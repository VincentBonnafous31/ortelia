# model-from-file Specification

## Purpose

Commencer un modèle, dans la fenêtre de design, à partir d'un fichier de données : le geste, la boîte qui montre ce qui sera créé, et ce que la création change dans le modèle et la configuration.

## Requirements

### Requirement: Créer un modèle depuis un fichier
L'action `ImportModel` SHALL demander un fichier JSON (voir `file-chooser`), en déduire un modèle (voir `json-model-deduction`), puis ouvrir la boîte « Créer le modèle ». Le menu Fichier de la fenêtre de design SHALL la proposer. Elle SHALL s'appliquer dans la fenêtre de design seulement, quand le formulaire montré n'a pas de modification à appliquer.

#### Scenario: Fichier choisi
- **WHEN** dans un dossier vide en mode design, on choisit « Créer le modèle depuis un fichier JSON… », puis une copie de `reseau-exemple.json`
- **THEN** la boîte s'ouvre, et ni le modèle ni la configuration n'ont changé

#### Scenario: Hors de la fenêtre de design
- **WHEN** une application ordinaire cite une action `ImportModel` dans sa barre de menus
- **THEN** l'entrée est grisée

#### Scenario: Formulaire à appliquer
- **WHEN** le formulaire de la fenêtre de design a une modification non appliquée
- **THEN** l'entrée est grisée

### Requirement: Fichier illisible
Si la déduction échoue, la boîte « Ouverture du fichier impossible » SHALL dire pourquoi, comme pour une source, avec la ligne et la colonne pour un JSON mal formé. La boîte « Créer le modèle » MUST NOT s'ouvrir, et rien ne change.

#### Scenario: JSON mal formé
- **WHEN** on choisit un fichier dont une accolade n'est pas fermée
- **THEN** la boîte « Ouverture du fichier impossible » cite le fichier et la ligne, et le modèle est inchangé

### Requirement: Contenu de la boîte
La boîte SHALL montrer le nom du fichier, deux champs, le package et la classe racine, le nombre de classes et d'énumérés, la liste des classes avec leur super-classe et leur nombre de propriétés, et celle des énumérés avec leurs littéraux. Elle SHALL lister, s'il y en a, le contenu non repris avec sa raison, et les clés à vérifier. Elle SHALL dire si la configuration recevra la classe racine et la source, ou pourquoi non.

#### Scenario: Réseau
- **WHEN** la boîte est ouverte sur `reseau-exemple.json` dans un dossier vide
- **THEN** elle annonce 21 classes et 5 énumérés, ne montre pas de contenu écarté, et dit que la classe racine et la source `reseau-exemple.json` seront déclarées

#### Scenario: Contenu écarté
- **WHEN** le fichier a une liste de textes `tags` dans ses stations
- **THEN** la boîte cite `stations.tags` avec sa raison, et dit que la source ne sera pas déclarée

### Requirement: Noms proposés
Le package SHALL être proposé d'après le nom du fichier, en minuscules, chaque suite d'autres caractères que des lettres sans accent et des chiffres devenant `_`, et `_` précédant un chiffre initial. La classe racine SHALL être proposée de la même façon avec des majuscules initiales, ou `Racine` pour un fichier qui contient une liste. Si le fichier donne le nom de la classe racine (`_type_`), son champ SHALL montrer ce nom sans pouvoir être modifié.

#### Scenario: Noms du réseau
- **WHEN** la boîte est ouverte sur `reseau-exemple.json`
- **THEN** le package proposé est `reseau_exemple`, et la classe racine `ReseauExemple`

### Requirement: Noms refusés
« Créer » SHALL être grisé, avec la raison sous le champ, si un nom est vide ou n'est pas un identifiant (des lettres sans accent, des chiffres et `_`, sans chiffre au début), si le package existe déjà dans le modèle, ou si une classe déduite, un énuméré ou un type de base a déjà le nom de la classe racine.

#### Scenario: Classe racine déjà prise
- **WHEN** on tape `Station` comme classe racine
- **THEN** « Créer » est grisé, et la raison dit qu'une classe a déjà ce nom

#### Scenario: Package existant
- **WHEN** le modèle a déjà un package `reseau_exemple`
- **THEN** « Créer » est grisé jusqu'à ce que l'on change ce nom

### Requirement: Modèle créé
« Créer » SHALL ajouter au modèle, en une transaction, un package qui contient les classes et les énumérés, sans changer ce qui existe. Chaque classe, attribut, contenance et littéral SHALL recevoir son libellé, comme un élément créé à la main (voir `label-sync`). Le package SHALL être sélectionné dans l'arbre. Rien n'est écrit avant Enregistrer. « Annuler » et Échap SHALL ne rien changer.

#### Scenario: Réseau créé
- **WHEN** on tape `meteo` et `Reseau`, puis « Créer »
- **THEN** le modèle a un package `meteo` de 21 classes et 5 énumérés, sans problème de validation, la révision a augmenté de un, et le dossier ne contient toujours que `reseau-exemple.json`

#### Scenario: Libellés créés
- **WHEN** la configuration a les langues `fr` et `en`, et que l'on crée ce modèle
- **THEN** l'attribut `altitude` de `Station` a un libellé, de texte `altitude` dans les deux langues

#### Scenario: Modèle existant gardé
- **WHEN** l'annuaire est en mode design, et que l'on crée le package `meteo` depuis `reseau-exemple.json`
- **THEN** les classes de l'annuaire sont inchangées, et sa configuration ne reçoit ni source ni racine

#### Scenario: Annulation
- **WHEN** on répond « Annuler »
- **THEN** le modèle, la configuration et la révision sont inchangés

### Requirement: Application reliée au fichier
Si la configuration déclare un modèle sans classe racine, n'a aucune source, que rien n'a été écarté, que le fichier n'est pas un de ceux de l'application, et qu'aucun `_type_` ne nomme une classe déjà présente dans le modèle, « Créer » SHALL aussi, dans la même transaction, désigner la classe racine et ajouter une source de ce fichier, modifiable, dont la cible est `/`, ou la contenance de la racine pour un fichier qui contient une liste. Le chemin de la source SHALL être écrit comme celui d'un fichier existant choisi pour une vue (voir `view-configuration`).

#### Scenario: Données chargées
- **WHEN** le modèle du réseau vient d'être créé dans un dossier vide
- **THEN** la configuration a la racine `Reseau` et une source `reseau-exemple` de fichier `reseau-exemple.json` et de cible `/`, et l'application a chargé 43 objets, sans erreur

#### Scenario: Fichier qui contient une liste
- **WHEN** on crée le modèle depuis une copie de `personnes.json`, dans un dossier vide
- **THEN** la source a pour cible `/personnes`, et l'application a dix personnes

#### Scenario: Contenu écarté
- **WHEN** le fichier a une liste de textes, et que l'on répond « Créer »
- **THEN** le package est créé, et la configuration n'a ni classe racine ni source

#### Scenario: Fichier de l'application
- **WHEN** on choisit le fichier du modèle de l'application, qui n'a ni racine ni source
- **THEN** la boîte dit que ce fichier fait partie de l'application, et « Créer » n'ajoute pas de source

#### Scenario: Nom de classe déjà pris
- **WHEN** le modèle a une classe `Camera`, et que le fichier a des objets de `_type_` `Camera`
- **THEN** la boîte cite `Camera`, et « Créer » n'ajoute ni racine ni source

#### Scenario: De bout en bout
- **WHEN** le modèle du réseau est créé, que l'on ajoute une vue table des données `/stations`, que l'on enregistre, puis que l'on rouvre le dossier
- **THEN** le dossier contient `app.json`, le modèle et `reseau-exemple.json`, et la table montre les deux stations, sans erreur ni avertissement

### Requirement: Affichage de la boîte de création d'un modèle
L'interface SHALL dessiner la boîte avec ses deux champs, le premier ayant le focus, ses listes dans une zone qui défile, puis ses boutons, et traduire la saisie et les clics en intentions. Tant qu'elle est ouverte, le reste de la fenêtre SHALL NOT recevoir d'intention.

#### Scenario: Nom vidé
- **WHEN** dans un test sans écran, on vide le champ de la classe racine
- **THEN** « Créer » est désactivé
