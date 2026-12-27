# Spec Delta

## ADDED Requirements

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
