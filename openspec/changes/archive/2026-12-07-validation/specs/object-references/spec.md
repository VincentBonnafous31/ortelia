# Spec Delta

## MODIFIED Requirements

### Requirement: Résolution à l'ouverture
À l'ouverture d'une application, après la lecture de toutes les sources, le système SHALL résoudre chaque référence non contenante : son identifiant est cherché parmi les objets de la classe cible et de ses sous-classes, dans toutes les sources, par leur attribut identifiant. Un identifiant porté par un seul objet SHALL donner un lien vers lui. Un identifiant porté par aucun objet, ou par plusieurs, SHALL laisser la référence non résolue, avec son identifiant ; elle est signalée par la validation (voir `validation`). La résolution SHALL NOT compter comme une modification : aucune source n'est modifiée à l'ouverture.

#### Scenario: Cible dans une autre source
- **WHEN** on ouvre `examples/model-editor`, et que l'on lit la référence `type` de l'attribut `nom` de `Personne`
- **THEN** elle donne un lien vers le type de base `String`, lu de la source `types-de-base`

#### Scenario: Cible d'une sous-classe
- **WHEN** on lit la référence `type` de l'attribut `notes` de `Personne`, dont le type déclaré de la référence est la classe abstraite `Type`
- **THEN** elle donne un lien vers l'objet `DataType` nommé `TexteLong`

#### Scenario: Identifiant introuvable
- **WHEN** une copie de `examples` est ouverte, où la classe `Annuaire` de `annuaire.model.json` a la référence `personnes` de type `Personnes`
- **THEN** l'ouverture réussit, et la référence `type` de `personnes` est non résolue avec l'identifiant `Personnes`

#### Scenario: Identifiant ambigu
- **WHEN** une copie de `examples` est ouverte, où `annuaire.model.json` déclare un type de donnée nommé `String`
- **THEN** la référence `type` de l'attribut `nom` de `Personne` est non résolue avec l'identifiant `String`

#### Scenario: Ouverture sans modification
- **WHEN** on ouvre `examples/model-editor`
- **THEN** aucune source n'est modifiée, et le titre de la fenêtre n'a pas d'astérisque

### Requirement: Identifiants absents du journal
Les messages du journal liés aux références non contenantes (résolution, écriture) SHALL NOT citer un identifiant lu dans les données : seulement la source, le chemin de la donnée, des classes du modèle et des compteurs. Le message montré à l'utilisateur, lui, cite l'identifiant.

#### Scenario: Identifiant introuvable journalisé
- **WHEN** une copie de `examples` est ouverte, où la référence `personnes` a le type `Personnes`
- **THEN** le journal ne contient pas `Personnes`, et le problème de validation de cette référence, montré dans la boîte des erreurs de validation, le cite

## ADDED Requirements

### Requirement: Nouvelle résolution après une transaction
À la fin de chaque transaction qui laisse des références non contenantes non résolues, le Document SHALL les résoudre de nouveau, comme à l'ouverture. Cette résolution SHALL NOT être enregistrée dans le journal, ni rendre une source modifiée : le fichier écrit ne change pas. Sans référence non résolue, rien n'est fait. Un lien déjà résolu SHALL NOT être changé.

#### Scenario: Classe recréée
- **WHEN** sur une copie de `examples`, dans l'éditeur, on supprime la classe `Personne` en gardant les identifiants, puis on crée une classe dans le package et la nomme `Personne`
- **THEN** la référence `type` de `personnes` désigne la nouvelle classe, et la validation ne donne plus de problème de référence non résolue

#### Scenario: Ambiguïté levée
- **WHEN** une copie de `examples` est ouverte, où `annuaire.model.json` déclare un type de donnée nommé `String`, puis on le renomme `Chaine` et applique
- **THEN** la référence `type` de l'attribut `nom` de `Personne` désigne le type de base `String`

#### Scenario: Sans modification de source
- **WHEN** sur une copie de `examples` ouverte avec la référence `personnes` de type `Personnes`, on renomme la classe `Personne` en `Personnes` dans l'éditeur et applique
- **THEN** la référence `type` de `personnes` désigne la classe renommée, la transaction ne contient que le renommage, et seule la source `modele` est modifiée, par ce renommage

#### Scenario: Lien inchangé
- **WHEN** dans l'éditeur, la référence `type` de `personnes` désigne la classe `Personne`, puis on crée une seconde classe nommée `Personne`
- **THEN** la référence désigne toujours la première classe, et la validation signale l'identifiant en double sur les deux classes
