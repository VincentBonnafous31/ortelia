# object-references Specification

## Purpose

Désigner d'autres objets sans les contenir : références non contenantes lues par l'identifiant de leur cible, résolues à l'ouverture, laissées non résolues avec leur identifiant quand la cible est supprimée, écrites par l'identifiant actuel de la cible et montrées par les identifiants de leurs cibles.

## Requirements

### Requirement: Lien vers un objet
Une référence non contenante (voir `metamodel`) SHALL être gardée dans le Store comme un lien vers l'objet qu'elle désigne, ou, faute de cible, comme une référence **non résolue** qui garde l'identifiant lu. Une référence simple vaut un lien, une référence non résolue ou rien ; une liste est une suite de liens et de références non résolues, dans l'ordre du fichier. Un lien MUST NOT contenir sa cible : la cible garde son conteneur, et la navigation dans l'arbre de contenance (enfants, conteneur, parcours d'un sous-arbre) ignore les références non contenantes.

#### Scenario: Super-classe d'une classe
- **WHEN** on ouvre `examples/model-editor`, et que l'on lit la référence `superClass` de l'objet `Class` nommé `Attribute`
- **THEN** elle donne un lien vers l'objet `Class` nommé `Feature`, dont le conteneur reste son package

#### Scenario: Sous-arbre sans les objets désignés
- **WHEN** on parcourt le sous-arbre de l'objet `Class` nommé `Annuaire`
- **THEN** le parcours donne la classe et sa référence `personnes`, mais pas la classe `Personne`, que la référence désigne sans la contenir

### Requirement: Résolution à l'ouverture
À l'ouverture d'une application, après la lecture de toutes les sources, le système SHALL résoudre chaque référence non contenante : son identifiant est cherché parmi les objets de la classe cible et de ses sous-classes, dans toutes les sources, par leur attribut identifiant. Un identifiant porté par un seul objet SHALL donner un lien vers lui. Un identifiant porté par aucun objet, ou par plusieurs, SHALL laisser la référence non résolue et donner un diagnostic de la source qui contient la référence, avec le chemin de la donnée. La résolution SHALL NOT compter comme une modification : aucune source n'est modifiée à l'ouverture. Une référence non résolue SHALL NOT être résolue de nouveau avant la réouverture de l'application.

#### Scenario: Cible dans une autre source
- **WHEN** on ouvre `examples/model-editor`, et que l'on lit la référence `type` de l'attribut `nom` de `Personne`
- **THEN** elle donne un lien vers le type de base `String`, lu de la source `types-de-base`

#### Scenario: Cible d'une sous-classe
- **WHEN** on lit la référence `type` de l'attribut `notes` de `Personne`, dont le type déclaré de la référence est la classe abstraite `Type`
- **THEN** elle donne un lien vers l'objet `DataType` nommé `TexteLong`

#### Scenario: Identifiant introuvable
- **WHEN** une copie de `examples` est ouverte, où la classe `Annuaire` de `annuaire.model.json` a la référence `personnes` de type `Personnes`
- **THEN** l'ouverture réussit, la référence `type` de `personnes` est non résolue avec l'identifiant `Personnes`, et la source `modele` a un diagnostic qui cite `Personnes` et le chemin de la référence

#### Scenario: Identifiant ambigu
- **WHEN** une copie de `examples` est ouverte, où `annuaire.model.json` déclare un type de donnée nommé `String`
- **THEN** la référence `type` de l'attribut `nom` de `Personne` est non résolue avec l'identifiant `String`, et la source `modele` a un diagnostic qui cite `String`

#### Scenario: Ouverture sans modification
- **WHEN** on ouvre `examples/model-editor`
- **THEN** aucune source n'est modifiée, et le titre de la fenêtre n'a pas d'astérisque

### Requirement: Suppression d'une cible
Quand un objet désigné par des références non contenantes est supprimé, avec ou sans ses descendants, chacune de ces références SHALL devenir non résolue, avec l'identifiant de l'objet au moment de sa suppression. L'objet qui portait la référence SHALL NOT être supprimé.

#### Scenario: Classe désignée supprimée
- **WHEN** sur une copie de `examples`, on supprime la classe `Personne` dans l'éditeur, puis lit la référence `type` de `personnes` d'`Annuaire`
- **THEN** la référence `personnes` existe toujours, et son `type` est non résolu avec l'identifiant `Personne`

#### Scenario: Enregistrée telle quelle
- **WHEN** après cette suppression, on enregistre
- **THEN** dans le fichier de modèle enregistré, la référence `personnes` a toujours `"type": "Personne"`

### Requirement: Écriture par l'identifiant actuel
Une référence non contenante SHALL être écrite par l'identifiant actuel de sa cible, comme un texte ; une liste, par un tableau de ces textes, dans son ordre. Une référence non résolue SHALL être écrite par l'identifiant qu'elle garde. Une référence simple vide, une liste vide, et un lien vers un objet sans identifiant SHALL être omis.

#### Scenario: Classe renommée
- **WHEN** sur une copie de `examples`, on renomme la classe `Personne` en `Individu` dans l'éditeur, applique, puis enregistre
- **THEN** dans le fichier de modèle enregistré, la référence `personnes` d'`Annuaire` a `"type": "Individu"`, et le fichier se compile comme un modèle

#### Scenario: Liste de liens
- **WHEN** une application d'essai a une référence non contenante multiple, lue avec les identifiants `["b", "a"]`, puis écrite
- **THEN** le fichier écrit a la même liste, `["b", "a"]`, dans cet ordre

### Requirement: Source modifiée par le renommage d'une cible
Changer l'identifiant d'un objet SHALL rendre modifiées, en plus de la source qui contient l'objet, toutes les sources qui contiennent une référence non contenante résolue vers lui. Enregistrer les écrit toutes.

#### Scenario: Cible et référence dans deux sources
- **WHEN** une application d'essai a deux sources, la première avec un objet d'identifiant `a`, la seconde avec une référence vers lui, et que l'on change l'identifiant `a` en `b` dans la première, puis enregistre
- **THEN** les deux sources sont écrites, et le fichier de la seconde a la référence `"b"`

### Requirement: Référence montrée par l'identifiant de sa cible
Là où la configuration montre une référence non contenante (libellé et gabarit de libellé d'une présentation, colonne d'une table, champ d'un formulaire), le système SHALL montrer l'identifiant actuel de sa cible ; pour une référence non résolue, l'identifiant qu'elle garde ; rien pour une référence vide ; les identifiants séparés par `, ` pour une liste. Une colonne SHALL trier et filtrer ces textes comme des textes. Le champ d'une référence non contenante SHALL être un champ de texte non modifiable, désactivé, même quand un objet est montré.

#### Scenario: Gabarit qui cite une référence
- **WHEN** on ouvre `examples/model-editor` et déplie `Classe : Personne`
- **THEN** son premier enfant a pour libellé `Attribut nom : String`

#### Scenario: Libellé suivi après un renommage
- **WHEN** on renomme la classe `Personne` en `Individu`, puis applique
- **THEN** sous `Classe : Annuaire`, la référence a pour libellé `Référence personnes : Individu`

#### Scenario: Référence non résolue montrée
- **WHEN** après la suppression de la classe `Personne`, on déplie `Classe : Annuaire`
- **THEN** la référence a toujours pour libellé `Référence personnes : Personne`

#### Scenario: Champ non modifiable
- **WHEN** on sélectionne `Classe : Attribute` dans l'arbre de l'éditeur
- **THEN** le champ `Super-classe` vaut `Feature` et il est désactivé

### Requirement: Identifiants absents du journal
Les messages du journal liés aux références non contenantes (résolution, diagnostics, écriture) SHALL NOT citer un identifiant lu dans les données : seulement la source, le chemin de la donnée, des classes du modèle et des compteurs. Le message montré à l'utilisateur, lui, cite l'identifiant.

#### Scenario: Identifiant introuvable journalisé
- **WHEN** une copie de `examples` est ouverte, où la référence `personnes` a le type `Personnes`
- **THEN** le journal ne contient pas `Personnes`, et le diagnostic montré dans la barre des avertissements le cite
