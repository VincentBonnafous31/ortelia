# model-from-file Specification

## Purpose

Commencer un modèle, dans la fenêtre de design, à partir d'un fichier de données : le geste, la boîte qui montre ce qui sera créé, et ce que la création change dans le modèle et la configuration.

## Requirements

### Requirement: Créer un modèle depuis un fichier
L'action `ImportModel` SHALL demander un fichier JSON (voir `file-chooser`), en tirer un modèle (voir `json-schema-model` pour un JSON Schema, `json-model-deduction` pour un fichier de données), puis ouvrir la boîte « Créer le modèle ». Elle SHALL s'appliquer quand le seul objet sélectionné dans le widget qui la propose est un modèle que l'on peut modifier.

#### Scenario: Fichier choisi
- **WHEN** dans un dossier vide en mode design, on fait un clic droit sur le nœud `Modèle`, on choisit « Nouveau package depuis un fichier JSON ou JSON Schema… », puis une copie de `reseau-exemple.json`
- **THEN** la boîte s'ouvre, et ni le modèle ni la configuration n'ont changé

#### Scenario: Autre nœud de l'arbre
- **WHEN** on fait un clic droit sur un package, sur l'application ou sur le groupe des types de base
- **THEN** le menu contextuel ne montre pas l'entrée

#### Scenario: Hors de la fenêtre de design
- **WHEN** une application ordinaire cite une action `ImportModel` dans le bandeau d'une table
- **THEN** l'entrée est grisée

#### Scenario: Formulaire à appliquer
- **WHEN** le formulaire de la fenêtre de design a une modification non appliquée, et que l'on fait un clic droit sur le nœud `Modèle`
- **THEN** la boîte des modifications non appliquées s'ouvre, comme pour toute sélection, et aucun fichier n'est demandé avant sa réponse

### Requirement: Fichier illisible
Si la déduction échoue, la boîte « Ouverture du fichier impossible » SHALL dire pourquoi, comme pour une source, avec la ligne et la colonne pour un JSON mal formé. La boîte « Créer le modèle » MUST NOT s'ouvrir, et rien ne change.

#### Scenario: JSON mal formé
- **WHEN** on choisit un fichier dont une accolade n'est pas fermée
- **THEN** la boîte « Ouverture du fichier impossible » cite le fichier et la ligne, et le modèle est inchangé

### Requirement: Contenu de la boîte
La boîte SHALL montrer le nom du fichier et ce qu'il est, fichier de données ou JSON Schema, deux champs, le package et la classe racine, le nombre de classes et d'énumérés, la liste des classes avec leur super-classe et leur nombre de propriétés, celle des énumérés avec les textes de leurs littéraux, et celle des types de donnée. Elle SHALL lister, s'il y en a, le contenu non repris avec sa raison, les règles non reprises d'un schéma, et les clés à vérifier. Elle SHALL dire si la configuration recevra la classe racine et la source, ou pourquoi non.

#### Scenario: Réseau
- **WHEN** la boîte est ouverte sur `reseau-exemple.json` dans un dossier vide
- **THEN** elle annonce 21 classes et 5 énumérés, ne montre pas de contenu écarté, et dit que la classe racine et la source `reseau-exemple.json` seront déclarées

#### Scenario: Contenu écarté
- **WHEN** les stations du fichier ont la clé `wind-speed`
- **THEN** la boîte cite `stations.wind-speed` avec sa raison, et dit que la source ne sera pas déclarée

#### Scenario: Schéma
- **WHEN** la boîte est ouverte sur un schéma dont une propriété `pas` a un `multipleOf`
- **THEN** elle dit que le fichier est un JSON Schema, et cite `pas` et `multipleOf` parmi les règles non reprises

### Requirement: Noms proposés
Le package SHALL être proposé d'après le nom du fichier, sans son extension `.json` ou `.schema.json`, en minuscules, chaque suite d'autres caractères que des lettres sans accent et des chiffres devenant `_`, et `_` précédant un chiffre initial. La classe racine SHALL être proposée de la même façon avec des majuscules initiales, ou `Racine` pour un fichier qui contient une liste. Pour un schéma dont la racine désigne une définition, le nom de sa classe SHALL être proposé. Si le fichier donne le nom de la classe racine (`_type_`), son champ SHALL montrer ce nom sans pouvoir être modifié.

#### Scenario: Noms du réseau
- **WHEN** la boîte est ouverte sur `reseau-exemple.json`
- **THEN** le package proposé est `reseau_exemple`, et la classe racine `ReseauExemple`

#### Scenario: Nom d'un schéma
- **WHEN** la boîte est ouverte sur `reseau.schema.json`, dont la racine est décrite sur place
- **THEN** le package proposé est `reseau`, et la classe racine `Reseau`

### Requirement: Noms refusés
« Créer » SHALL être grisé, avec la raison sous le champ, si un nom est vide ou n'est pas un identifiant (des lettres sans accent, des chiffres et `_`, sans chiffre au début), si le package existe déjà dans le modèle, ou si une classe déduite, un énuméré ou un type de base a déjà le nom de la classe racine.

#### Scenario: Classe racine déjà prise
- **WHEN** on tape `Station` comme classe racine
- **THEN** « Créer » est grisé, et la raison dit qu'une classe a déjà ce nom

#### Scenario: Package existant
- **WHEN** le modèle a déjà un package `reseau_exemple`
- **THEN** « Créer » est grisé jusqu'à ce que l'on change ce nom

### Requirement: Modèle créé
« Créer » SHALL ajouter au modèle, en une transaction, un package qui contient les classes, les énumérés et les types de donnée, sans changer ce qui existe. Chaque classe, attribut, contenance et littéral SHALL recevoir son libellé, comme un élément créé à la main (voir `label-sync`) ; si le schéma lui donne un titre, ce titre SHALL en être le texte, dans chaque langue. Chaque classe SHALL aussi recevoir sa présentation par défaut, sans section (voir `presentation-sync`). Le package SHALL être sélectionné dans l'arbre. Rien n'est écrit avant Enregistrer. « Annuler » et Échap SHALL ne rien changer.

#### Scenario: Réseau créé
- **WHEN** on tape `meteo` et `Reseau`, puis « Créer »
- **THEN** le modèle a un package `meteo` de 21 classes et 5 énumérés, sans problème de validation, la révision a augmenté de un, et le dossier ne contient toujours que `reseau-exemple.json`

#### Scenario: Libellés créés
- **WHEN** la configuration a les langues `fr` et `en`, et que l'on crée ce modèle
- **THEN** l'attribut `altitude` de `Station` a un libellé, de texte `altitude` dans les deux langues

#### Scenario: Présentations créées
- **WHEN** l'on crée ce modèle
- **THEN** la configuration a 21 présentations, une par classe, sans section, et la révision a augmenté de un

#### Scenario: Modèle existant gardé
- **WHEN** l'annuaire est en mode design, et que l'on crée le package `meteo` depuis `reseau-exemple.json`
- **THEN** les classes de l'annuaire sont inchangées, et sa configuration ne reçoit ni source ni racine

#### Scenario: Annulation
- **WHEN** on répond « Annuler »
- **THEN** le modèle, la configuration et la révision sont inchangés

#### Scenario: Libellés d'un schéma
- **WHEN** la configuration a les langues `fr` et `en`, et que l'on crée le modèle d'un schéma où `altitude` a pour titre `Altitude du capteur`, et `active` aucun titre
- **THEN** le libellé d'`altitude` a pour texte `Altitude du capteur` dans les deux langues, et celui d'`active` le texte `active`

### Requirement: Application reliée au fichier
Pour un fichier de données, si la configuration déclare un modèle sans classe racine, n'a aucune source, que rien n'a été écarté, que le fichier n'est pas un de ceux de l'application, et qu'aucun `_type_` ne nomme une classe déjà présente dans le modèle, « Créer » SHALL aussi, dans la même transaction, désigner la classe racine et ajouter une source de ce fichier, modifiable, dont la cible est `/`, ou la contenance de la racine pour un fichier qui contient une liste. Le chemin de la source SHALL être écrit comme celui d'un fichier existant choisi pour une vue (voir `view-configuration`).

#### Scenario: Données chargées
- **WHEN** le modèle du réseau vient d'être créé dans un dossier vide
- **THEN** la configuration a la racine `Reseau` et une source `reseau-exemple` de fichier `reseau-exemple.json` et de cible `/`, et l'application a chargé 43 objets, sans erreur

#### Scenario: Fichier qui contient une liste
- **WHEN** on crée le modèle depuis une copie de `personnes.json`, dans un dossier vide
- **THEN** la source a pour cible `/personnes`, et l'application a dix personnes

#### Scenario: Contenu écarté
- **WHEN** les stations du fichier ont la clé `wind-speed`, et que l'on répond « Créer »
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

#### Scenario: Listes de valeurs
- **WHEN** les stations du fichier ont des listes `tags`, `seuils` et `niveaux`, de textes, de nombres et de codes, et que l'on crée le modèle dans un dossier vide
- **THEN** le fichier devient la source, l'application le charge sans erreur, et enregistrer la source après avoir renommé une station garde toutes ces listes

### Requirement: Affichage de la boîte de création d'un modèle
L'interface SHALL dessiner la boîte avec ses deux champs, le premier ayant le focus, ses listes dans une zone qui défile, puis ses boutons, et traduire la saisie et les clics en intentions. Tant qu'elle est ouverte, le reste de la fenêtre SHALL NOT recevoir d'intention.

#### Scenario: Nom vidé
- **WHEN** dans un test sans écran, on vide le champ de la classe racine
- **THEN** « Créer » est désactivé

### Requirement: Import proposé dans l'arbre
Le menu contextuel de l'arbre de design SHALL proposer l'action `ImportModel` sous « Nouveau package », pour un fichier JSON comme pour un JSON Schema. Le menu Fichier SHALL NOT la proposer.

#### Scenario: Menu Fichier
- **WHEN** la fenêtre de design est ouverte
- **THEN** son menu `Fichier` commence par `Recharger le modèle`, et n'a pas d'entrée pour créer un modèle

### Requirement: Application reliée à un schéma
Un schéma ne contient pas de données : « Créer » SHALL NOT ajouter de source. Si la configuration déclare un modèle sans classe racine et n'a aucune source, et qu'aucun `_type_` ne nomme une classe déjà présente dans le modèle, « Créer » SHALL désigner la classe racine, dans la même transaction, même si du contenu a été écarté. La boîte SHALL le dire, et dire que la source des données reste à ajouter. Une classe racine abstraite, que la configuration refuse, SHALL NOT être désignée, et la boîte SHALL le dire.

#### Scenario: Schéma dans un dossier vide
- **WHEN** on crée le modèle d'un schéma dans un dossier vide
- **THEN** la configuration a la classe racine, et aucune source

#### Scenario: Racine abstraite
- **WHEN** le schéma est un `oneOf` de deux objets de `_type_` `A` et `B`, et que l'on crée son modèle dans un dossier vide
- **THEN** la configuration n'a pas de classe racine, et n'a pas d'erreur

#### Scenario: Application déjà reliée
- **WHEN** l'annuaire est en mode design, et que l'on crée le modèle d'un schéma
- **THEN** sa classe racine et ses sources sont inchangées

#### Scenario: Données conformes au schéma
- **WHEN** le modèle d'un schéma du réseau vient d'être créé dans un dossier vide, et que l'on ajoute la source d'un fichier conforme, de cible `/`, puis une vue table des données `/stations`
- **THEN** la table montre les stations du fichier, sans erreur ni problème de validation
