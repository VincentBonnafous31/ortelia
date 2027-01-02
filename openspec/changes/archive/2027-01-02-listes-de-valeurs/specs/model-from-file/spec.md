# Spec Delta

## MODIFIED Requirements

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
