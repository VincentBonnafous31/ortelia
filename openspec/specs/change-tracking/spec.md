# change-tracking Specification

## Purpose

Faire passer toute modification des données d'une application par un seul point, le Document, qui la trace : une révision qui augmente à chaque transaction, et un journal qui dit ce qui a changé, pour que la présentation sache quels caches sont périmés et que les incréments suivants puissent bâtir l'indicateur « modifié » et l'enregistrement.

## Requirements

### Requirement: Seule voie de modification
Hors de la bibliothèque du modèle, les données d'une application SHALL ne pouvoir être modifiées que par le Document : création, modification, suppression et intégration d'un fragment. Le Store que tient le Document MUST rester lisible par tous, sans pouvoir être modifié directement.

#### Scenario: Modification directe du Store impossible
- **WHEN** un code extérieur à la bibliothèque du modèle tente de modifier un attribut directement par le Store d'un Document
- **THEN** ce code ne compile pas, ce que vérifie un test de non-compilation

#### Scenario: Lecture par le Store
- **WHEN** un code extérieur à la bibliothèque du modèle lit les attributs et parcourt les enfants des objets d'un Document
- **THEN** il obtient les valeurs et les enfants que le Document a enregistrés

### Requirement: Racine du Document
Un Document SHALL être créé pour une classe de racine, qui MUST être concrète, et il contient dès sa création un objet racine de cette classe, sans aucun enfant. Sa révision vaut alors 0 et son journal est vide. La racine MUST NOT être supprimée : on la remplace en intégrant un fragment à la racine.

#### Scenario: Document neuf
- **WHEN** on crée un Document pour la classe `Racine` du modèle de l'annuaire
- **THEN** le Document a une racine de classe `Racine`, dont la référence `annuaire` est vide, sa révision vaut 0 et son journal est vide

#### Scenario: Racine abstraite refusée
- **WHEN** on crée un Document pour une classe abstraite
- **THEN** la création échoue avec une erreur qui cite la classe

#### Scenario: Suppression de la racine refusée
- **WHEN** on demande au Document de supprimer sa racine
- **THEN** la suppression échoue, la racine existe toujours et le journal ne reçoit rien

### Requirement: Transactions
Toute modification SHALL être faite dans une transaction, qui regroupe des opérations appliquées tout de suite, dans l'ordre. À la fin d'une transaction qui a changé quelque chose, la révision augmente de un et le journal reçoit la transaction, avec ses changements dans l'ordre. Une transaction qui n'a rien changé MUST laisser la révision et le journal tels quels.

#### Scenario: Trois modifications dans une transaction
- **WHEN** une transaction change le nom, le prénom et la date de naissance d'une personne, dans un Document de révision 4
- **THEN** la révision vaut 5, et le journal reçoit une seule transaction, de révision 5, avec les trois changements dans cet ordre

#### Scenario: Transaction vide
- **WHEN** une transaction se termine sans aucune opération
- **THEN** la révision et le journal sont inchangés

### Requirement: Changement de valeur enregistré
Un changement de valeur SHALL être enregistré avec l'objet, l'attribut, l'ancienne valeur et la nouvelle, textes compris ; une valeur absente est notée comme telle. Donner à un attribut la valeur qu'il a déjà MUST NOT rien enregistrer. Une valeur refusée (mauvais type, littéral inconnu) MUST NOT rien enregistrer, et l'attribut garde sa valeur.

#### Scenario: Ancienne et nouvelle valeur
- **WHEN** une transaction remplace le nom « Dupont » d'une personne par « Dupond »
- **THEN** le journal contient un changement de valeur sur cette personne et l'attribut `nom`, d'ancienne valeur « Dupont » et de nouvelle valeur « Dupond »

#### Scenario: Valeur inchangée
- **WHEN** une transaction donne à l'attribut `nom` d'une personne la valeur « Dupont » qu'il a déjà, et ne fait rien d'autre
- **THEN** la révision et le journal sont inchangés

#### Scenario: Valeur refusée
- **WHEN** une transaction donne un texte à l'attribut `nombre_enfants`, de type `Int`, qui valait 2
- **THEN** l'opération échoue, `nombre_enfants` vaut toujours 2, et le journal ne reçoit aucun changement pour cette opération

### Requirement: Création et suppression enregistrées
La création d'un objet SHALL être enregistrée avec l'objet, sa classe, son conteneur, la référence et sa position dans la liste. Sa suppression SHALL être enregistrée avec l'objet, son conteneur, la référence et la position qu'il y occupait ; l'objet et ses descendants ne désignent alors plus aucun objet. Une suppression en lot enregistre un changement par objet supprimé.

#### Scenario: Création enregistrée
- **WHEN** une transaction crée une personne en fin de la liste `personnes`, qui contient déjà dix personnes
- **THEN** le journal contient une création de cette personne, de classe `Personne`, dans la référence `personnes` de l'annuaire, à la position 10

#### Scenario: Suppression enregistrée
- **WHEN** une transaction supprime la troisième personne de l'annuaire
- **THEN** le journal contient une suppression de cette personne, de la référence `personnes` de l'annuaire, à la position 2, et cette personne ne désigne plus aucun objet

#### Scenario: Suppression en lot
- **WHEN** une transaction supprime d'un coup la première, la troisième et la cinquième de cinq personnes
- **THEN** la liste contient la deuxième puis la quatrième, la révision n'augmente que de un, et la transaction contient trois suppressions

### Requirement: Consultation des changements
Le Document SHALL rendre sa révision courante, et les transactions dont la révision est postérieure à une révision donnée, dans l'ordre. Seule une transaction qui change quelque chose fait évoluer la révision : la lecture des données, même répétée, MUST la laisser telle quelle.

#### Scenario: Changements depuis une révision
- **WHEN** un consommateur a noté la révision 3, puis deux transactions modifient le Document
- **THEN** les changements depuis la révision 3 sont ces deux transactions, dans l'ordre, et les changements depuis la révision courante sont vides

#### Scenario: Lectures sans effet
- **WHEN** on lit mille fois des attributs et des enfants d'un Document
- **THEN** sa révision n'a pas changé

### Requirement: Intégration d'un fragment dans une branche
Le Document SHALL remplacer le contenu d'une branche, c'est-à-dire d'une référence de contenance d'un objet, ou de la racine, par les objets d'un fragment, dans l'ordre du fragment. La transaction ne contient qu'un changement : la branche et ses nouveaux objets. Les anciens objets de la branche et leurs descendants ne désignent plus aucun objet ; ceux des autres branches gardent leurs identifiants.

#### Scenario: Remplacement d'une liste
- **WHEN** on intègre dans la branche `stations` d'un réseau qui a deux stations et une zone un fragment de trois stations
- **THEN** la branche `stations` contient les trois stations du fragment, dans leur ordre, les deux anciennes stations et leurs équipements ne désignent plus aucun objet, la zone garde son identifiant, et le journal reçoit une transaction qui ne contient qu'un changement : la branche `stations` et ses trois nouveaux objets

#### Scenario: Valeurs intactes après intégration
- **WHEN** on intègre un fragment dont les objets ont des valeurs de tous les types de base et un texte plus long qu'un bloc de l'arène des textes
- **THEN** les objets intégrés ont exactement les mêmes valeurs et les mêmes enfants que dans le fragment, et leurs identifiants diffèrent de tous ceux que le Document a déjà attribués

#### Scenario: Remplacement de la racine
- **WHEN** on intègre à la racine un fragment qui contient un objet de la classe de la racine
- **THEN** cet objet devient la racine, l'ancienne racine et tous ses descendants ne désignent plus aucun objet, et le journal reçoit un seul changement, qui porte sur la racine

### Requirement: Fragment non conforme refusé
Un fragment est construit pour un type et une multiplicité : un objet, ou une liste d'objets. L'intégration MUST être refusée, et le Document laissé tel quel, quand ce type ou cette multiplicité n'est pas celui de la branche, quand le fragment ne contient aucun objet pour la racine, ou quand il a été construit avec un autre modèle.

#### Scenario: Fragment d'un autre type
- **WHEN** on intègre dans la branche `stations` un fragment construit pour la branche `zones`
- **THEN** l'intégration échoue, la branche `stations` est inchangée, et ni la révision ni le journal ne changent

#### Scenario: Liste pour une référence simple
- **WHEN** on intègre dans la référence simple `annuaire` de la racine un fragment construit pour une liste d'annuaires
- **THEN** l'intégration échoue et la racine garde son annuaire

#### Scenario: Racine vide
- **WHEN** on intègre à la racine un fragment construit pour la racine mais qui ne contient aucun objet
- **THEN** l'intégration échoue et la racine est inchangée

### Requirement: Changement de lien enregistré
Une transaction SHALL pouvoir donner pour cible à une référence non contenante simple un objet vivant de sa classe cible ou d'une sous-classe, ou la vider. Le changement SHALL être enregistré avec l'objet, la référence, l'ancien lien et le nouveau, chacun valant un objet, l'identifiant gardé d'une référence non résolue, ou rien. Donner à une référence le lien qu'elle a déjà MUST NOT rien enregistrer. Une cible d'une autre classe, ou un objet supprimé, MUST être refusé sans rien enregistrer, et la référence garde son lien.

#### Scenario: Ancien et nouveau lien
- **WHEN** une transaction donne à la référence `type` d'un article, qui désigne le type `String`, le type `Texte`
- **THEN** le journal contient un changement de lien sur cet article et la référence `type`, d'ancien lien `String` et de nouveau lien `Texte`

#### Scenario: Référence non résolue remplacée
- **WHEN** une transaction donne le type `String` à la référence `type` d'un article, non résolue avec l'identifiant `Inconnu`
- **THEN** le journal contient un changement de lien dont l'ancien lien est l'identifiant gardé `Inconnu`, et la référence désigne `String`

#### Scenario: Lien vidé
- **WHEN** une transaction vide la référence `type` d'un article qui désigne `String`
- **THEN** la référence est vide, et le journal contient un changement de lien d'ancien lien `String` et sans nouveau lien

#### Scenario: Lien inchangé
- **WHEN** une transaction donne à la référence `type` d'un article le type `String` qu'elle désigne déjà, et ne fait rien d'autre
- **THEN** la révision et le journal sont inchangés

#### Scenario: Cible d'une autre classe refusée
- **WHEN** une transaction donne pour `type` à un article un autre article
- **THEN** l'opération échoue, la référence désigne toujours son type, et le journal ne reçoit aucun changement pour cette opération

#### Scenario: Cible supprimée refusée
- **WHEN** une transaction donne pour `type` à un article un type supprimé auparavant
- **THEN** l'opération échoue, et la référence garde son lien

### Requirement: Retrait d'un lien d'une liste enregistré
Une transaction SHALL pouvoir retirer une entrée d'une liste de références non contenantes : un lien ou une référence non résolue, à une position donnée. Le changement SHALL être enregistré avec l'objet, la référence, la position de l'entrée avant son retrait et l'entrée retirée (un objet, ou l'identifiant gardé d'une référence non résolue). Les autres entrées SHALL garder leur ordre. Une position hors de la liste MUST être refusée sans rien enregistrer.

#### Scenario: Entrée retirée
- **WHEN** une transaction retire l'entrée de position 1 de la liste `uses` d'un article qui désigne `String`, `Texte` et `Date`
- **THEN** la liste désigne `String` puis `Date`, et le journal contient un retrait de lien sur cet article et la référence `uses`, à la position 1, de l'entrée `Texte`

#### Scenario: Référence non résolue retirée
- **WHEN** une transaction retire de la liste `uses` d'un article son entrée non résolue d'identifiant `Inconnu`
- **THEN** la liste ne la contient plus, et l'entrée retirée enregistrée est l'identifiant gardé `Inconnu`

#### Scenario: Position hors de la liste
- **WHEN** une transaction retire l'entrée de position 5 d'une liste `uses` de deux entrées
- **THEN** l'opération échoue, la liste est inchangée, et le journal ne reçoit aucun changement pour cette opération

### Requirement: Déplacement enregistré
Une transaction SHALL pouvoir déplacer un objet, avec tout son contenu, à une position d'une référence de contenance qui accepte sa classe. L'objet et ses descendants SHALL garder leur identité, leurs valeurs et les références qui les désignent. Le journal SHALL recevoir un seul changement, avec l'objet, son ancienne place et la nouvelle : conteneur, référence et position.

#### Scenario: Objet déplacé d'un conteneur à l'autre
- **WHEN** une transaction déplace la première classe d'un package à la fin des classes d'un autre
- **THEN** la classe et ses attributs sont les mêmes objets, avec leurs valeurs, et le journal contient un seul déplacement, avec l'ancienne place et la nouvelle

#### Scenario: Référence vers un objet déplacé
- **WHEN** une transaction déplace dans un autre package un énuméré, type d'un attribut
- **THEN** l'attribut désigne toujours cet énuméré

#### Scenario: Déplacement sans effet
- **WHEN** une transaction déplace un objet à la place qu'il occupe déjà, et ne fait rien d'autre
- **THEN** la révision et le journal sont inchangés

### Requirement: Déplacement impossible refusé
Un déplacement MUST être refusé, sans rien changer ni enregistrer, vers une référence qui n'accepte pas la classe de l'objet, qui est pleine, ou qui est dans l'objet lui-même, à une position hors de la liste, ou pour la racine.

#### Scenario: Objet dans lui-même
- **WHEN** une transaction déplace un package dans un de ses propres sous-packages
- **THEN** l'opération échoue, le document est inchangé, et le journal ne reçoit rien

#### Scenario: Référence simple occupée
- **WHEN** une transaction déplace un objet dans une référence simple qui en contient un autre
- **THEN** l'opération échoue, et les deux objets gardent leur place

### Requirement: Objet enveloppé ou remplacé par son contenu
Une transaction SHALL pouvoir mettre à la place d'un objet un objet neuf qui le contient, et, à l'inverse, mettre un enfant à la place de son conteneur, supprimé avec ses autres enfants. L'objet gardé SHALL garder son identité et son contenu, y compris dans une référence simple, obligatoire ou non.

#### Scenario: Objet enveloppé dans une référence simple
- **WHEN** une transaction enveloppe l'objet que contient une référence simple
- **THEN** la référence contient l'objet neuf, qui contient l'ancien, le même objet qu'avant

#### Scenario: Conteneur remplacé par son enfant
- **WHEN** une transaction met un enfant à la place de son conteneur, deuxième d'une liste de trois
- **THEN** l'enfant est le deuxième de la liste, et le conteneur et ses autres enfants ne désignent plus aucun objet

### Requirement: Source d'un objet déplacé
Un déplacement SHALL rendre modifiées la source de la branche que l'objet quitte et celle de la branche où il arrive, ainsi que les sources dont un fichier écrirait un autre nom pour cet objet ou son contenu.

#### Scenario: Déplacement dans une source
- **WHEN** une transaction déplace un objet à l'intérieur de la branche d'une source
- **THEN** cette source est modifiée, et aucune autre

### Requirement: Ajout d'un lien à une liste enregistré
Une transaction SHALL pouvoir ajouter un objet du document à la fin d'une liste de références non contenantes. Le changement SHALL être enregistré avec l'objet, la référence et la cible. Les autres entrées SHALL garder leur place. Une cible supprimée ou d'une classe que la référence n'accepte pas MUST être refusée sans rien enregistrer.

#### Scenario: Entrée ajoutée
- **WHEN** une transaction ajoute le type `Texte` à la liste `uses` d'un article
- **THEN** la liste finit par `Texte`, et le journal contient un ajout de lien sur cet article, la référence `uses` et ce type

#### Scenario: Classe refusée
- **WHEN** une transaction ajoute un article à la liste `uses`, qui désigne des types
- **THEN** l'opération échoue, la liste est inchangée, et le journal ne reçoit aucun changement pour cette opération

### Requirement: Lien déplacé
Une transaction SHALL pouvoir faire passer le lien d'une référence non contenante simple d'un objet à un autre de la même classe déclarante : le second objet reçoit le lien, même non résolu, et la référence du premier est vidée. Le journal SHALL enregistrer un changement de lien pour chacun des deux objets. Une référence vide MUST NOT rien changer.

#### Scenario: Lien non résolu déplacé
- **WHEN** l'objet `a` a une référence non résolue `Inconnu`, et l'objet `b` une référence vers `T`, puis qu'on déplace le lien de `a` vers `b`
- **THEN** la référence de `b` est non résolue, avec `Inconnu`, celle de `a` est vide, et le journal donne l'ancien et le nouveau lien des deux

### Requirement: Changement d'une liste de valeurs enregistré
Remplacer la liste de valeurs d'un attribut SHALL donner un seul changement de valeur, avec l'ancienne liste et la nouvelle, complètes. Donner à un attribut une liste égale à la sienne, valeur par valeur et dans le même ordre, MUST NOT rien enregistrer.

#### Scenario: Liste changée
- **WHEN** une transaction remplace les `tags` `cote`, `vent` d'une station par `cote`, `port`
- **THEN** le journal contient un seul changement pour `tags`, d'ancienne valeur `cote`, `vent` et de nouvelle valeur `cote`, `port`

#### Scenario: Liste égale
- **WHEN** une transaction donne à `tags` la liste qu'il a déjà, et ne fait rien d'autre
- **THEN** la révision et le journal sont inchangés

#### Scenario: Liste vidée
- **WHEN** une transaction donne une liste vide à `tags`, qui vaut `cote`
- **THEN** le journal contient un changement d'ancienne valeur `cote` et de nouvelle valeur absente
