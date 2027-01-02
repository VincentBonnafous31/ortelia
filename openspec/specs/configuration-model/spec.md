# configuration-model Specification

## Purpose

Décrire le format de `app.json` par un modèle intégré à Ortelia, pour lire, modifier et écrire la configuration d'une application comme des données, sans rien en perdre.

## Requirements

### Requirement: Modèle de la configuration intégré à Ortelia
Ortelia SHALL inclure dans l'exécutable un modèle du format de `app.json`, de nom réservé `ortelia:app`, qu'un fichier de modèle importe par ce nom, sans fichier sur le disque. Il MUST se compiler sans erreur. Il SHALL importer `ortelia:metamodel` et décrire une condition par les classes de condition du métamodèle, sans les déclarer de nouveau. Sa classe racine SHALL être `Application`.

#### Scenario: Modèle compilé
- **WHEN** le système charge `ortelia:app`
- **THEN** le chargement réussit, et le modèle contient la classe `Application` et les classes du métamodèle

#### Scenario: Modèle importé par une application
- **WHEN** un fichier de modèle importe `ortelia:app` et déclare une référence de contenance vers `Application`
- **THEN** le chargement réussit, sans fichier `ortelia:app` sur le disque

#### Scenario: Conditions partagées
- **WHEN** on examine dans le modèle chargé la référence `visible` d'un élément de formulaire, `when` d'une règle d'icône et `when` d'un enfant d'arbre
- **THEN** chacune est une référence de contenance vers la classe `Condition` du métamodèle

#### Scenario: Aucun nom partagé avec le métamodèle
- **WHEN** on compare les noms des classes et des énumérés déclarés par `ortelia:app` à ceux du métamodèle
- **THEN** aucun n'est commun aux deux

### Requirement: Noms de la configuration en références
Une clé de `app.json` qui cite par son nom un autre objet de la configuration SHALL être, dans le modèle, une référence non contenante vers la classe de cet objet : un texte (`TextLabel`), une icône, un canal, une action, une source, un jeu de présentations, un sélecteur, un créateur, une fenêtre secondaire ou une langue.

#### Scenario: Références de l'annuaire
- **WHEN** `test-data/annuaire/app.json` est lu comme des données
- **THEN** le titre de la fenêtre désigne l'objet `TextLabel` de clé `annuaire-titre`, l'envoi de la table l'objet canal `personne`, l'icône par défaut de la présentation de `Personne` l'objet icône `personne`, et la langue de chaque texte un objet langue

#### Scenario: Liste de canaux reçus
- **WHEN** le widget de la vue `proprietes` déclare `"receive": ["personne"]`
- **THEN** sa référence multiple `receive` désigne l'objet canal `personne`

#### Scenario: Même nom pour deux genres
- **WHEN** une configuration a un canal `personne` et une icône `personne`
- **THEN** chaque référence désigne l'objet du genre attendu, sans ambiguïté

#### Scenario: Canal inconnu
- **WHEN** une table envoie sur le canal `client`, que la configuration ne déclare pas
- **THEN** la référence est non résolue, garde le nom `client`, et la validation la signale

#### Scenario: Fenêtre d'une action
- **WHEN** une action `OpenWindow` déclare `"window": "fiches"`
- **THEN** sa référence `window` désigne l'objet de `windows` d'identifiant `fiches`

### Requirement: Éléments du modèle en références
Une clé de `app.json` qui cite une classe du modèle de l'application SHALL être, dans le modèle, une référence non contenante vers la classe `Class` du métamodèle : racine, classe d'une présentation, d'un formulaire, d'une action (`owner`, `class`), d'une classe choisissable ou d'un libellé. La clé `element` d'un libellé SHALL être une référence vers `ModelElement`.

#### Scenario: Classe d'une présentation
- **WHEN** l'annuaire est lu comme des données, avec `annuaire.model.json` dans le même document
- **THEN** la racine désigne l'objet `Class` nommé `Racine`, l'action `ajouter-personne` l'objet `Class` `Annuaire`, et l'action `supprimer-personne` l'objet `Class` `Personne`

#### Scenario: Éléments des libellés
- **WHEN** l'annuaire est lu de la même façon
- **THEN** les libellés `Personne`, `Personne.nom` et `SituationFamiliale.MARIE` désignent respectivement un objet `Class`, un objet `Attribute` et un objet `EnumLiteral`

#### Scenario: Classe renommée
- **WHEN** dans un document qui tient la configuration et le modèle de l'annuaire, la classe `Personne` est renommée `Individu`, puis les deux sources sont écrites
- **THEN** `app.json` cite `Individu` pour la présentation et `Individu.nom` pour le libellé de l'attribut

### Requirement: Chemins de la configuration en textes
Un chemin de la configuration SHALL être, dans le modèle, un attribut texte : `path`, `data`, `target`, la source d'un sélecteur, la référence d'une action `Create`. L'écriture d'un fichier MUST NOT changer ces textes d'après les noms actuels du modèle, contrairement à une référence. Seul Appliquer les met à jour, quand il renomme un élément qu'ils traversent (voir `object-chooser`, « Chemin qui suit un renommage »).

#### Scenario: Colonne et attribut renommé
- **WHEN** une transaction du Document renomme l'attribut `nom` de `Personne` en `patronyme`, sans passer par Appliquer, puis la configuration est écrite
- **THEN** la colonne de la table a toujours le chemin `nom`

### Requirement: Configuration lue comme des données
Un `app.json` que le système accepte SHALL se lire comme les données d'une application dont le modèle contient `ortelia:app`, avec les modèles qu'il cite dans le même document. L'ouverture MUST NOT donner d'erreur ni de problème de validation pour l'annuaire et pour l'application de design.

#### Scenario: Annuaire en données
- **WHEN** une copie de `test-data/annuaire/app.json` et de son modèle est lue comme des données
- **THEN** l'ouverture réussit sans erreur ni problème de validation, et l'objet `Application` contient un objet `Labels` de deux langues, trois présentations et une fenêtre dont le contenu est un objet `Split`

#### Scenario: Application de design en données
- **WHEN** une copie de `ortelia:design/app.json`, de son modèle et des modèles que celui-ci importe est lue comme des données
- **THEN** l'ouverture réussit sans erreur ni problème de validation, et l'objet `Application` contient ses trois jeux de présentations et ses six sélecteurs

### Requirement: Configuration réécrite sans perte
Un `app.json` lu comme des données puis écrit SHALL rester un `app.json` valide, qui déclare la même application. Relu, il MUST donner les mêmes objets, des mêmes classes, avec les mêmes valeurs et les mêmes cibles, dans le même ordre. Une seconde écriture MUST donner les mêmes octets que la première.

#### Scenario: Aller-retour des deux configurations
- **WHEN** l'annuaire et l'application de design sont lus comme des données, écrits, puis relus
- **THEN** les objets relus sont ceux de l'original, et chaque fichier réécrit donne, une fois lu comme une configuration, les mêmes déclarations que l'original

#### Scenario: Application réécrite ouverte
- **WHEN** on ouvre l'application depuis son `app.json` réécrit
- **THEN** elle s'ouvre sans erreur ni avertissement, et montre les mêmes titre, menus, en-têtes, champs et libellés que l'original, dans chaque langue

#### Scenario: Libellé d'un attribut
- **WHEN** l'annuaire est réécrit
- **THEN** le libellé du nom d'une personne a `"element": "Personne.nom"`, et celui de la classe `"element": "Personne"`

#### Scenario: Arbre sans enfant
- **WHEN** une présentation qui déclare un arbre sans enfant est réécrite
- **THEN** le fichier garde une clé `tree` pour elle, et les objets de sa classe restent des feuilles, même si une super-classe déclare des enfants

#### Scenario: Écriture stable
- **WHEN** un `app.json` écrit par Ortelia est relu puis écrit de nouveau
- **THEN** le second fichier est identique au premier, octet pour octet

### Requirement: Valeurs par défaut de la configuration
Un attribut du modèle SHALL déclarer pour valeur par défaut celle que le format donne à la clé absente, quand elle est la même dans tous les cas : ordre d'un tri, lecture seule d'une source, niveaux dépliés d'un arbre, bandeau d'un formulaire. Celle de `Application.formatVersion` MUST être la version du format de `app.json` que le système lit.

#### Scenario: Version d'une application neuve
- **WHEN** on compile `ortelia:app`
- **THEN** l'attribut `formatVersion` de `Application` a pour valeur par défaut `0.32`, la version que le système lit

#### Scenario: Clé absente gardée absente
- **WHEN** un critère de tri sans clé `order` est lu comme une donnée, puis écrit
- **THEN** le fichier écrit n'a pas de clé `order` pour ce critère
