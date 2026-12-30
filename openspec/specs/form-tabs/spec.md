# form-tabs Specification

## Purpose

Répartir les éléments d'un formulaire dans des onglets, dont un seul est montré à la fois : le choix de l'onglet courant, ce que deviennent les valeurs et les problèmes des onglets cachés, et l'onglet montré pour un objet reçu.

## Requirements

### Requirement: Onglet courant
Un élément `Tabs` d'un formulaire SHALL montrer les titres de ses onglets, dans l'ordre de `app.json`, et les éléments du seul onglet courant. À l'ouverture de la vue, l'onglet courant SHALL être le premier. Choisir un titre SHALL en faire l'onglet courant, sans changer ni le document, ni la copie de travail. Ce choix SHALL être possible aussi sans objet montré et pour une source en lecture seule.

#### Scenario: Premier onglet à l'ouverture
- **WHEN** dans une copie de l'annuaire, le formulaire de `Personne` a un élément `Tabs` de deux onglets, `nom` dans le premier et `notes` dans le second, et que l'application s'ouvre
- **THEN** le formulaire a deux titres d'onglet, montre `nom`, et ne montre pas `notes`

#### Scenario: Autre onglet choisi
- **WHEN** l'on choisit ensuite le second onglet, une personne étant montrée
- **THEN** le formulaire montre `notes` et ne montre plus `nom`, la révision du document n'a pas changé, et Appliquer reste inactif

#### Scenario: Source en lecture seule
- **WHEN** l'objet montré est dans une source en lecture seule, et que l'on choisit le second onglet
- **THEN** ses éléments sont montrés, leurs champs désactivés

### Requirement: Onglet gardé d'un objet à l'autre
L'onglet courant SHALL rester le même quand la vue montre un autre objet de la même classe, et être retrouvé quand elle revient à cette classe. Il SHALL NOT être enregistré dans l'état de session.

#### Scenario: Autre personne
- **WHEN** le second onglet est montré pour `Dupont`, et que l'on sélectionne `Durand`
- **THEN** le second onglet est encore montré

#### Scenario: Retour à une classe
- **WHEN** une vue sans classe montre le second onglet d'une personne, puis l'annuaire, puis une autre personne
- **THEN** le second onglet est montré

#### Scenario: Application rouverte
- **WHEN** le second onglet est montré, puis que l'application est fermée et rouverte avec son état de session
- **THEN** le premier onglet est montré

### Requirement: Titre d'un onglet
Le titre d'un onglet SHALL être le texte de sa clé `label` dans la langue courante, ou `#clé#` s'il n'en a pas, avec le même avertissement que le titre d'un groupe.

#### Scenario: Titre traduit
- **WHEN** la clé d'un onglet a pour textes `Adresse` en français et `Address` en anglais, et que la langue passe à `en`
- **THEN** le titre de l'onglet est `Address`, et l'onglet courant n'a pas changé

#### Scenario: Titre sans texte
- **WHEN** aucun texte ne porte la clé `onglet-adresse` d'un onglet
- **THEN** son titre est `#onglet-adresse#`, et un avertissement de libellé manquant cite cette clé

### Requirement: Éléments d'un onglet placés
Chaque onglet SHALL avoir sa propre grille, de colonnes `[0, 1]` par défaut comme un groupe, et ses éléments s'y placent et s'y masquent comme ceux d'un groupe. L'élément `Tabs` SHALL occuper toute la ligne de sa grille, sauf étendue déclarée, et la hauteur du seul onglet courant. Il peut être dans un groupe ou dans un autre onglet.

#### Scenario: Champ sous les onglets
- **WHEN** un formulaire a un élément `Tabs`, puis un champ
- **THEN** le champ est à la ligne qui suit celle des onglets, quel que soit l'onglet courant

#### Scenario: Élément visible selon une condition
- **WHEN** un champ du second onglet déclare `visible` si `contact_autorise` vaut `true`, et que la case est décochée dans le premier onglet, sans appliquer
- **THEN** le second onglet ne montre pas ce champ

#### Scenario: Onglets dans un onglet
- **WHEN** le second onglet contient un autre élément `Tabs`
- **THEN** chacun des deux éléments a son propre onglet courant

### Requirement: Valeurs d'un onglet caché
Les changements faits dans un onglet SHALL rester dans la copie de travail quand on en montre un autre, et être écrits par Appliquer avec ceux de tous les onglets, dans une seule transaction. Choisir un onglet SHALL compter comme le départ du champ où l'on saisissait.

#### Scenario: Deux onglets modifiés
- **WHEN** l'on change `nom` dans le premier onglet et `notes` dans le second, puis que l'on applique
- **THEN** le document a les deux valeurs, et sa révision a augmenté de un

#### Scenario: Nombre en cours de saisie
- **WHEN** l'on tape `3` dans le champ `nombre_enfants` du premier onglet, puis que l'on choisit le second sans quitter le champ autrement
- **THEN** la copie de travail a la valeur 3

### Requirement: Problèmes d'un onglet
Le titre d'un onglet SHALL porter la marque du problème le plus grave parmi ceux de la copie de travail sur ses champs visibles et sur les objets de ses contenus, que l'onglet soit courant ou non, avec leurs messages en infobulle. Sans problème, il n'a pas de marque. Le bandeau SHALL compter les problèmes de tous les onglets.

#### Scenario: Erreur dans un onglet caché
- **WHEN** l'on vide `nom`, obligatoire, dans le premier onglet, puis que l'on choisit le second
- **THEN** le titre du premier porte la marque d'une erreur, celui du second n'en a pas, et le bandeau compte une erreur

#### Scenario: Erreur corrigée
- **WHEN** l'on revient au premier onglet et que l'on saisit un nom
- **THEN** son titre n'a plus de marque

### Requirement: Onglet d'un objet reçu
Quand un formulaire montre un objet reçu dans un contenu (voir `form-view`), l'onglet qui tient ce contenu SHALL devenir l'onglet courant, à chaque niveau d'onglets.

#### Scenario: Problème d'une colonne
- **WHEN** dans l'annuaire en mode design, l'onglet « Comportement des champs » de `Présentation : Personne` est montré, et que l'on clique sur le problème d'une de ses colonnes dans la table des problèmes
- **THEN** l'onglet « Table » est montré, et la ligne de cette colonne est sélectionnée

### Requirement: Affichage des onglets
L'interface SHALL dessiner les titres au-dessus de la grille de l'onglet courant, celui de l'onglet courant distingué des autres (voir « Contour des titres »), et passer à la ligne ceux qui ne tiennent pas dans la vue. Un clic sur un titre, ou son activation au clavier, SHALL émettre l'intention qui montre cet onglet. Pour l'accessibilité, un titre SHALL avoir le rôle d'onglet et dire s'il est sélectionné. L'interface SHALL NOT décider de l'onglet courant ni de sa marque.

#### Scenario: Clic sur un titre
- **WHEN** dans un test sans écran, on clique sur le titre du second onglet
- **THEN** l'interface émet l'intention qui montre cet onglet, et rien d'autre

#### Scenario: Vue étroite
- **WHEN** dans un test sans écran, la vue est trop étroite pour les titres de quatre onglets
- **THEN** tous les titres sont dans la largeur de la vue, sur plusieurs lignes

### Requirement: Contour des titres
Chaque titre SHALL avoir un contour aux deux angles du haut arrondis, posé sur une ligne qui va d'un bord à l'autre de ce que les onglets montrent. Cette ligne SHALL s'interrompre sous le titre courant, et son contour avoir la couleur de la ligne, différente de celle des autres titres. Si les titres occupent plusieurs lignes, chacune a la sienne. Un titre survolé, ou qui a le focus du clavier, SHALL se distinguer, qu'il soit courant ou non, sans changer de taille. Les onglets de la boîte d'images SHALL être dessinés de la même façon.

#### Scenario: Titre courant ouvert sur son contenu
- **WHEN** dans un test sans écran, un formulaire montre le second de ses trois onglets
- **THEN** la ligne va du bord gauche du formulaire au bord gauche du second titre, puis de son bord droit au bord droit du formulaire

#### Scenario: Titres sur plusieurs lignes
- **WHEN** dans un test sans écran, les titres occupent deux lignes, le titre courant étant dans la première
- **THEN** la ligne sous la première s'interrompt sous le titre courant, et celle sous la seconde est continue

#### Scenario: Focus d'un titre
- **WHEN** dans un test sans écran, le titre courant reçoit le focus du clavier, puis un autre titre
- **THEN** le contour de chacun change tant qu'il l'a, et aucun titre ne bouge

#### Scenario: Titre survolé
- **WHEN** dans un test sans écran, le pointeur passe sur le titre courant, puis sur un autre titre
- **THEN** le fond de chacun change tant que le pointeur est sur lui, et aucun titre ne bouge
