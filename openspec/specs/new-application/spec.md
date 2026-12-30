# new-application Specification

## Purpose

Décrire une application commencée dans un dossier sans `app.json` : ce qu'elle contient au départ, ce que montre la fenêtre de design, et la création de ses fichiers par Enregistrer.

## Requirements

### Requirement: Application d'un dossier sans `app.json`
Ouverte sur un dossier existant qui ne contient pas de `app.json`, la présentation SHALL tenir une application vide, sans erreur : la fenêtre principale a pour titre le nom du dossier, une taille de 1000 × 700 points et la barre de menus par défaut, sans contenu. Elle MUST NOT écrire de fichier avant que l'utilisateur enregistre.

#### Scenario: Dossier vide
- **WHEN** on ouvre le dossier vide `stock`
- **THEN** la fenêtre a pour titre `stock`, montre les menus `Fichier` et `Affichage` et rien d'autre, aucune boîte n'est ouverte, et le code de sortie est 0

#### Scenario: Rien d'écrit
- **WHEN** ensuite on entre en mode design, on en sort, puis on ferme la fenêtre
- **THEN** aucune question n'est posée, et le dossier est toujours vide

### Requirement: Contenu de départ
En mode design, la fenêtre de design d'une telle application SHALL montrer une configuration minimale et un modèle vide, sans problème de validation : `id` et `name` sont le nom du dossier, `labels` a une langue, la première du système réduite à sa langue seule (`fr` pour `fr-FR`), sinon `en`, `icons`, `styles`, `actions` et `presentations` sont vides, `window` est sans contenu, et `model.file` vaut `<nom du dossier>.model.json`. Si un fichier de ce nom existe déjà dans le dossier, il SHALL être lu à la place du modèle vide.

#### Scenario: Configuration et modèle de départ
- **WHEN** le dossier vide `stock` est ouvert avec la langue du système `fr-FR`, puis entre en mode design
- **THEN** la configuration a pour nom `stock`, la seule langue `fr` et le fichier de modèle `stock.model.json`, le modèle n'a aucun package, et la table des problèmes est vide

#### Scenario: Modèle déjà présent
- **WHEN** le dossier `stock` contient un `stock.model.json` valide et pas de `app.json`, puis entre en mode design
- **THEN** la fenêtre de design montre les classes de ce fichier

### Requirement: Application construite dans la fenêtre de design
La fenêtre principale SHALL suivre une application nouvelle comme une autre (voir `model-preview` et `configuration-preview`), dès sa première modification validée.

#### Scenario: De rien à une table
- **WHEN** dans un dossier vide en mode design, on crée une classe `Stock` qui contient une liste `articles` d'`Article`, on la choisit comme racine, puis on ajoute une source de fichier `articles.json` et de branche `/articles`, une vue table de ces données et une action qui crée un article
- **THEN** la fenêtre principale montre la table vide, et l'action y ajoute un article

#### Scenario: Enregistrée puis rouverte
- **WHEN** ensuite on nomme et applique cet article, on enregistre le modèle et les données, puis on rouvre le dossier
- **THEN** le dossier contient `app.json`, `stock.model.json` et `articles.json`, et la table montre l'article, sans erreur

### Requirement: Fichiers à créer
Enregistrer, dans la fenêtre de design, SHALL créer `app.json` et le fichier de modèle qu'il cite s'ils n'existent pas encore, même sans modification. Un fichier à créer SHALL NOT compter comme une modification non enregistrée tant que rien n'a changé. Les actions Recharger SHALL être grisées pour un fichier qui n'existe pas encore. Si un autre programme a créé le fichier entre-temps, Enregistrer MUST NOT l'écraser : l'échec SHALL être montré par la boîte « Enregistrement impossible ».

#### Scenario: Enregistrer sans rien changer
- **WHEN** dans un dossier vide en mode design, on enregistre
- **THEN** `app.json` et le modèle vide sont créés, et l'application se rouvre sans erreur

#### Scenario: Modification abandonnée
- **WHEN** l'on crée une classe, puis que l'on sort du mode design en répondant Ne pas enregistrer
- **THEN** aucun fichier n'est écrit, et la fenêtre principale est de nouveau vide

#### Scenario: Fichier apparu entre-temps
- **WHEN** un `app.json` est créé dans le dossier après l'ouverture, puis que l'on enregistre
- **THEN** ce fichier n'est pas changé, et la boîte « Enregistrement impossible » le cite
