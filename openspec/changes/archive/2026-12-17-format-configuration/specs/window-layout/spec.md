# Spec Delta

## MODIFIED Requirements

### Requirement: Arbre de disposition fourni par la présentation
La couche de présentation SHALL fournir l'arbre de disposition de la fenêtre principale, calculé depuis `window.content` : pour chaque split, son identifiant, sa direction, ses enfants dans l'ordre de `app.json` et la part de chaque enfant ; pour chaque vue, son identifiant et son widget. L'interface ne calcule pas cet arbre. Sans `window.content`, la présentation SHALL NOT fournir d'arbre.

#### Scenario: Disposition de l'annuaire
- **WHEN** la présentation est créée, sans interface et sans état de session, pour `examples/annuaire`
- **THEN** l'arbre de disposition est le split horizontal `general`, dont les enfants sont la vue arbre `arbre`, de part 0,2, puis le split horizontal `principal`, de part 0,8, dont les enfants sont la vue table `personnes`, de part 0,65, puis la vue formulaire `proprietes`, de part 0,35

#### Scenario: Splits imbriqués
- **WHEN** la présentation est créée pour une application dont le contenu est un split horizontal de la vue `a` et d'un split vertical `droite` des vues `b` et `c`
- **THEN** l'arbre de disposition a pour racine le split horizontal, dont le second enfant est le split vertical `droite`, d'enfants `b` puis `c`

### Requirement: Parts calculées depuis les poids
La part de chaque enfant d'un split SHALL être son poids divisé par la somme des poids du split, de sorte que les parts d'un split font 1. Un enfant qui ne déclare pas de poids (`weight`) SHALL avoir pour poids la moyenne de ceux que déclarent les autres enfants ; si aucun n'en déclare, les parts SHALL être égales.

#### Scenario: Poids en pourcentages
- **WHEN** les deux enfants d'un split déclarent les poids 65 et 35
- **THEN** ils ont les parts 0,65 et 0,35

#### Scenario: Poids quelconques
- **WHEN** les trois enfants d'un split déclarent les poids 2, 1 et 1
- **THEN** ils ont les parts 0,5, 0,25 et 0,25

#### Scenario: Poids absents
- **WHEN** aucun des trois enfants d'un split ne déclare de poids
- **THEN** chacun a une part d'un tiers

#### Scenario: Un enfant sans poids parmi d'autres
- **WHEN** les deux premiers enfants d'un split de trois déclarent les poids 20 et 80, et que le dernier n'en déclare pas
- **THEN** le dernier a une part d'un tiers

## ADDED Requirements

### Requirement: Fenêtre sans contenu
Sans `window.content`, la fenêtre principale SHALL montrer sa barre de menus et rien d'autre : ni texte, ni widget.

#### Scenario: Fenêtre vide
- **WHEN** dans un test sans écran, une application sans modèle ni contenu dessine une image en français
- **THEN** la fenêtre montre les menus `Fichier` et `Affichage`, et aucun autre texte ni widget

#### Scenario: Titre et taille
- **WHEN** la présentation est créée, sans interface, pour cette application, de `name` `Essai`, dont `window` déclare la largeur 800 et la hauteur 600
- **THEN** le titre de la fenêtre est `Essai`, et sa taille initiale 800 × 600 points
