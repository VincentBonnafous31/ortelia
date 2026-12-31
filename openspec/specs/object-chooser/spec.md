# object-chooser Specification

## Purpose

Choisir, dans une boîte qui montre en arbre des objets du document à partir d'un objet source, un objet ou un chemin de propriétés pour un champ du formulaire, selon un sélecteur déclaré dans `app.json` : jeu de présentations de l'arbre, source, classes qu'on peut choisir et forme de la réponse.

## Requirements

### Requirement: Ouverture de la boîte de choix
Le bouton de choix d'un champ (voir `form-view`) SHALL ouvrir la boîte de choix de son sélecteur, si celui-ci est un `TreeChooser` (voir `image-chooser` et `file-chooser` pour les autres genres). Elle a pour titre le libellé du champ, et elle montre un arbre dont la racine est l'objet source du sélecteur, dépliée. Tant que la boîte est ouverte, le reste de la fenêtre ne reçoit aucune interaction.

#### Scenario: Chemin d'une comparaison
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, que l'on sélectionne la contrainte `facetteMotif` de `DataType`, puis que l'on clique sur le bouton de choix du champ `Chemin` de la ligne `Comparaison`
- **THEN** la boîte de choix s'ouvre, de titre `Chemin`, et la racine de son arbre est la classe `DataType`, dépliée

### Requirement: Source d'un sélecteur
L'objet source d'un sélecteur à clé `source` SHALL être celui qu'elle désigne : un chemin absolu depuis la racine (`/`, ou `/r1/…/rn`, références simples de contenance), l'objet montré par le formulaire (`.`) ou son conteneur (`..`). L'objet montré est celui du formulaire, même pour un champ d'une ligne de contenu. Sans objet source, le bouton de choix est désactivé.

#### Scenario: Conteneur de l'objet montré
- **WHEN** la vue formulaire de l'éditeur montre la contrainte `bornes`, contenue par la classe `Feature`, et qu'un sélecteur de source `..` est ouvert depuis une ligne de sa condition, à n'importe quelle profondeur
- **THEN** la racine de l'arbre est la classe `Feature`

#### Scenario: Chemin absolu
- **WHEN** un sélecteur de source `/model` est ouvert dans l'éditeur
- **THEN** la racine de l'arbre est le modèle édité

### Requirement: Enfants d'une ligne de l'arbre de choix
Les enfants d'une ligne SHALL suivre l'arbre (`tree`) de la classe de son objet dans le jeu du sélecteur (voir `class-presentations`) : pour chaque enfant déclaré, dans l'ordre, les objets atteints par son chemin (`path`), à travers des références simples, contenantes ou non, puis le dernier maillon, dans l'ordre de sa liste. Un maillon vide ou non résolu n'atteint rien. Sans arbre déclaré, les enfants sont ceux de `tree-view`.

#### Scenario: Propriétés d'une classe
- **WHEN** l'arbre de `Class` du jeu du sélecteur déclare les enfants `attributes` puis `references`, et que la boîte montre la classe `Class` du métamodèle
- **THEN** les enfants de la racine sont ses attributs `name`, `abstract` et `qualified`, puis ses références `superClass`, `attributes`, `references` et `constraints`

#### Scenario: Cible d'une référence non contenante
- **WHEN** l'arbre de `Reference` du jeu déclare l'enfant `{ "path": "type" }`, et que la boîte montre la référence `superClass` de `Class`
- **THEN** l'enfant de la ligne `superClass` est la classe `Class`

### Requirement: Enfant déroulé en ligne
Un enfant déclaré avec `inline` à `true` SHALL être remplacé, à sa place, par les enfants de chacun des objets qu'il atteint, eux-mêmes déroulés de la même façon. Un objet déjà déroulé pour la même ligne MUST NOT l'être de nouveau : un héritage cyclique s'arrête.

#### Scenario: Propriétés héritées
- **WHEN** l'arbre de `Class` du jeu déclare `{ "path": "superClass", "inline": true }`, puis `attributes` et `references`, et que la boîte montre la classe `DataType` du métamodèle, qui hérite de `Type`
- **THEN** les enfants de la racine sont `name`, l'attribut de `Type`, puis `pattern`, `min`, `max`, `minLength`, `maxLength` et `baseType`, sans ligne pour `Type`

#### Scenario: Héritage cyclique
- **WHEN** dans un modèle édité, la classe `A` a pour super-classe `B`, et `B` a pour super-classe `A`
- **THEN** les enfants de la ligne de `A` sont les propriétés de `B`, héritées, puis celles de `A`, chacune une fois

### Requirement: Enfant sous condition
Un enfant déclaré avec une condition `when` SHALL n'être suivi que si la condition est vraie pour l'objet de la ligne, évaluée sur le document.

#### Scenario: Référence multiple non dépliée
- **WHEN** l'arbre de `Reference` du jeu déclare `{ "path": "type", "inline": true }` avec une condition `when` vraie pour une référence de borne supérieure absente ou 1, et que la boîte montre la classe `Class` du métamodèle
- **THEN** la ligne `superClass` a pour enfants les propriétés de `Class`, et la ligne `attributes`, de borne supérieure -1, est une feuille

### Requirement: Lignes identifiées par leur chemin
Une ligne de l'arbre de choix SHALL être identifiée par la suite des objets de la racine jusqu'à elle. Un même objet peut paraître sur plusieurs lignes, chacune dépliée ou repliée à part. Une ligne n'est calculée que lorsque son parent est déplié.

#### Scenario: Classe atteinte deux fois
- **WHEN** la boîte montre la classe `Class` du métamodèle, que l'on déplie `superClass`, puis, sous elle, de nouveau `superClass`
- **THEN** les lignes `superClass` de profondeur 1 et 2 sont dépliées toutes les deux, et replier l'une ne replie pas l'autre

### Requirement: Lignes choisissables
Une ligne SHALL être choisissable si la classe de son objet est l'une des classes choisissables du sélecteur, ou une de leurs sous-classes, et que la condition facultative de cette entrée est vraie pour l'objet. Dans une réponse `Objects`, l'objet MUST aussi être visible depuis l'objet du champ, au sens de la liste d'une référence (voir `form-editing`, « Cibles proposées ») ; un chemin d'une réponse `Path` ou `DataPath` traverse les références et n'est pas filtré ainsi. Dans une réponse `Path` ou `DataPath`, une ligne MUST aussi avoir, comme chaque ligne entre la racine et elle, un identifiant sans le séparateur du chemin (`.` ou `/`). La racine n'est choisissable que dans une réponse `DataPath`, aux mêmes conditions de classe. Une ligne qui n'est pas choisissable reste montrée, avec ses enfants.

#### Scenario: Identifiant avec le séparateur
- **WHEN** la boîte d'un sélecteur de réponse `DataPath` montre un objet identifié `kg/m`
- **THEN** sa ligne n'est pas choisissable

#### Scenario: Attribut seul choisissable
- **WHEN** le sélecteur n'accepte que `Attribute`, et que la boîte montre la classe `DataType`
- **THEN** les lignes `name` et `pattern` sont choisissables, et la ligne `baseType` ne l'est pas

#### Scenario: Référence simple
- **WHEN** le sélecteur n'accepte que `Reference` avec une condition vraie pour une borne supérieure absente ou 1, et que la boîte montre la classe `Class`
- **THEN** la ligne `superClass` est choisissable, et la ligne `attributes` ne l'est pas

#### Scenario: Classe d'un modèle non importé
- **WHEN** le modèle édité importe `rh.model.json`, qui importe `commun.model.json`, et que la boîte des classes est ouverte pour la super-classe d'une classe du modèle édité
- **THEN** les classes de `rh.model.json` sont choisissables, et celles de `commun.model.json` sont montrées sans être choisissables

### Requirement: Sélection dans la boîte de choix
Un clic sur une ligne SHALL la sélectionner, seule. Le bouton « Choisir » est actif seulement si la ligne sélectionnée est choisissable. Un double-clic sur une ligne choisissable vaut « Choisir » ; sur une autre ligne, il la déplie ou la replie.

#### Scenario: Choisir grisé
- **WHEN** dans la boîte d'un sélecteur qui n'accepte que `Attribute`, on clique sur la ligne `baseType`
- **THEN** la ligne `baseType` est sélectionnée, et « Choisir » est grisé

#### Scenario: Double-clic sur un attribut
- **WHEN** dans cette boîte, on double-clique sur la ligne `pattern`
- **THEN** la boîte se ferme, et la réponse est donnée comme par « Choisir »

### Requirement: Valeur actuelle à l'ouverture
À l'ouverture, la valeur actuelle du champ, dans la copie de travail, SHALL être dépliée et sélectionnée. Pour une réponse `Path`, chaque segment du texte, ou du chemin de données pour `DataPath` (`/` désignant la racine), est cherché parmi les enfants de la ligne précédente par l'identifiant de leur objet, le premier dans l'ordre ; pour une réponse `Objects`, la cible est cherchée en descendant de la racine par ses conteneurs. Les lignes trouvées sont dépliées ; si tout n'est pas trouvé, aucune ligne n'est sélectionnée.

#### Scenario: Chemin pointé retrouvé
- **WHEN** la boîte est ouverte depuis le champ `Chemin` de valeur `baseType.name`, dans la contrainte `facetteMotif` de `DataType`
- **THEN** la ligne `baseType` est dépliée, et la ligne `name` qui est sous elle est sélectionnée

#### Scenario: Chemin introuvable
- **WHEN** la boîte est ouverte depuis un champ `Chemin` de valeur `baseType.inconnu`
- **THEN** la ligne `baseType` est dépliée, et aucune ligne n'est sélectionnée

#### Scenario: Classe actuelle
- **WHEN** la boîte d'un sélecteur de source `/model` est ouverte depuis le champ `Super-classe` d'une classe dont la super-classe est `Type`, du package `ortelia`
- **THEN** le modèle et le package `ortelia` sont dépliés, et la ligne `Type` est sélectionnée

### Requirement: Réponse en chemin
Pour un sélecteur de réponse `Path`, « Choisir » SHALL donner le texte formé des identifiants des objets des lignes entre la racine, exclue, et la ligne choisie, comprise, joints par des points. Un objet déroulé en ligne n'a pas de ligne : il n'entre pas dans le texte.

#### Scenario: Chemin à travers une référence
- **WHEN** dans la boîte de la contrainte `facetteMotif`, on choisit la ligne `name` sous la ligne `baseType`
- **THEN** la réponse est `baseType.name`

#### Scenario: Propriété héritée
- **WHEN** dans la même boîte, on choisit la ligne `name` qui est enfant de la racine, attribut hérité de `Type`
- **THEN** la réponse est `name`

### Requirement: Réponse en objets
Pour un sélecteur de réponse `Objects`, « Choisir » SHALL donner l'objet de la ligne choisie.

#### Scenario: Classe choisie
- **WHEN** dans la boîte d'un sélecteur de source `/model` qui accepte `Class`, on choisit la ligne de la classe `Personne`
- **THEN** la réponse est la classe `Personne`

### Requirement: Réponse écrite dans le champ
La réponse SHALL être écrite dans le champ qui a ouvert la boîte, même non modifiable : un texte en devient la valeur, un objet est choisi comme dans la liste d'une référence (voir `form-editing`). Pour une ligne de contenu, elle va au brouillon (voir `form-contents`). Le document ne change qu'à Appliquer. Une réponse égale à la valeur actuelle ne modifie pas la copie.

#### Scenario: Chemin choisi puis appliqué
- **WHEN** dans la contrainte `facetteMotif`, on remplace par la boîte le chemin `baseType.name` de la comparaison par `pattern`, puis que l'on applique
- **THEN** avant d'appliquer, le formulaire est modifié et le document inchangé ; après, la comparaison du document a le chemin `pattern`

#### Scenario: Même valeur
- **WHEN** dans la boîte ouverte sur `baseType.name`, on choisit la ligne `name` sous `baseType`
- **THEN** le formulaire n'est pas modifié

### Requirement: Annuler la boîte de choix
« Annuler », la touche Échap ou la fermeture de la boîte SHALL la fermer sans rien changer.

#### Scenario: Annuler
- **WHEN** dans la boîte de la contrainte `facetteMotif`, on sélectionne la ligne `pattern`, puis que l'on clique sur « Annuler »
- **THEN** la boîte est fermée, le champ `Chemin` vaut toujours `baseType.name`, et le formulaire n'est pas modifié

### Requirement: Affichage de la boîte de choix
L'interface SHALL dessiner la boîte comme une boîte modale qui montre :
- l'arbre de choix, ligne par ligne, avec le retrait de la profondeur, le triangle d'une ligne dépliable, l'icône et le libellé de l'objet, comme l'arbre d'une vue ;
- la ligne sélectionnée en surbrillance ;
- les boutons « Choisir » et « Annuler ».

Les lignes, leurs textes et l'état des boutons viennent de la présentation.

#### Scenario: Lignes de la boîte
- **WHEN** la boîte de la contrainte `facetteMotif` est ouverte
- **THEN** l'interface montre la ligne de `DataType`, puis, en retrait, les lignes de ses propriétés, chacune avec son icône et son libellé, la ligne `name` sous `baseType` étant en surbrillance

### Requirement: Interactions de la boîte de choix traduites en intentions
Un clic sur une ligne, sur son triangle, un double-clic, « Choisir », « Annuler » et Échap SHALL être traduits par l'interface en intentions de la boîte, sans calcul de la ligne suivante ni de la réponse.

#### Scenario: Triangle d'une ligne
- **WHEN** on clique sur le triangle de la ligne `baseType`
- **THEN** l'interface émet l'intention qui déplie ou replie cette ligne, sans la sélectionner

### Requirement: Origines d'un sélecteur
L'objet source d'un sélecteur à clé `origins` SHALL être cherché depuis l'objet du champ, celui de la ligne pour un champ d'une ligne de contenu : de conteneur en conteneur, lui compris, le premier objet dont la classe est celle d'une origine, ou une de ses sous-classes, et dont le chemin de cette origine atteint un objet : celui-ci est la source. Un conteneur dont le chemin n'atteint rien est passé. La copie de travail SHALL compter : une référence choisie sans appliquer est suivie. Si aucun conteneur ne convient, le bouton est désactivé.

#### Scenario: Colonne d'une présentation
- **WHEN** dans l'annuaire en mode design, on ouvre la boîte du champ `Chemin` d'une colonne de `Présentation : Personne`
- **THEN** la racine de l'arbre est la classe `Personne`

#### Scenario: Conteneur le plus proche
- **WHEN** un sélecteur de la configuration accepte la classe `Attribute` sous une condition, et que l'on ouvre la boîte du `Chemin` de cette condition
- **THEN** la racine de l'arbre est la classe `Attribute`, celle de l'entrée choisissable

#### Scenario: Classe choisie sans appliquer
- **WHEN** une action `Create` sans classe contenante reçoit `Annuaire` dans son formulaire, sans appliquer
- **THEN** le bouton de choix de sa référence devient actif, et la racine de sa boîte est la classe `Annuaire`

#### Scenario: Données d'une table sans classe de départ
- **WHEN** le sélecteur des données d'une table a pour origines la classe `from` de la table et la classe racine de l'application, et que la table ne déclare pas `from`
- **THEN** la racine de sa boîte est la classe racine ; une fois `Capteur` choisi dans `from`, sans appliquer, elle est la classe `Capteur`

#### Scenario: Présentation sans classe
- **WHEN** une présentation n'a pas de classe
- **THEN** le bouton de choix du chemin de ses colonnes est désactivé

### Requirement: Réponse en chemin de données
Pour un sélecteur de réponse `DataPath`, « Choisir » SHALL donner les identifiants des objets des lignes entre la racine, exclue, et la ligne choisie, comprise, chacun précédé de `/`. La racine choisie donne `/`.

#### Scenario: Données d'une table
- **WHEN** dans la boîte des données de la vue `personnes`, on choisit la ligne `personnes` sous la ligne `annuaire`
- **THEN** la réponse est `/annuaire/personnes`

#### Scenario: Racine choisie
- **WHEN** dans la boîte des données de la vue `arbre`, on choisit la racine de l'arbre, la classe `Racine`
- **THEN** la réponse est `/`

### Requirement: Chemin qui suit un renommage
Quand Appliquer change l'identifiant d'un objet, chaque valeur du document qui se choisit par un sélecteur de réponse `Path` ou `DataPath`, et dont le chemin passait par cet objet, SHALL recevoir le nouvel identifiant à la place de l'ancien, dans la même transaction. Seul un chemin dont tous les segments étaient trouvés avant la modification SHALL être suivi, dans une source modifiable, et si le sélecteur a des origines ou part de la racine : un sélecteur de source `.` ou `..` part de l'objet qu'un formulaire montre. Le renommage d'un objet dans une ligne de contenu SHALL NOT être suivi. Un identifiant vidé, ou qui contient le séparateur du chemin, SHALL NOT être suivi, ni un renommage dont l'ancien ou le nouveau nom est aussi celui d'un autre objet au même endroit. Un chemin changé dans la même copie de travail SHALL suivre aussi.

#### Scenario: Segment du milieu
- **WHEN** dans le métamodèle ouvert comme modèle édité, la référence `baseType` de `DataType` est renommée `base`
- **THEN** le chemin `baseType.name` de la contrainte `facetteMotif` devient `base.name`

#### Scenario: Homonyme d'une autre classe
- **WHEN** deux classes ont chacune un attribut `nom`, et que celui de la première est renommé
- **THEN** seuls les chemins qui partent de la première classe changent

#### Scenario: Attribut hérité
- **WHEN** une colonne montre un attribut déclaré par la super-classe de la classe de la présentation, et que cet attribut est renommé
- **THEN** le chemin de la colonne reçoit le nouveau nom

#### Scenario: Nom déjà pris
- **WHEN** l'attribut `prenom` de `Personne` est renommé `nom`, appliqué, puis renommé `autre` et appliqué
- **THEN** aucun chemin ne change, ni à l'un ni à l'autre, et ceux qui citent `prenom` sont en erreur

#### Scenario: Chemin changé dans le même Appliquer
- **WHEN** dans un formulaire, on renomme l'objet montré et l'on choisit cet objet comme chemin d'une ligne de son contenu, puis on applique
- **THEN** le chemin de la ligne a le nouveau nom

#### Scenario: Chemin déjà faux
- **WHEN** une colonne a le chemin `inconnu`, et qu'un attribut est renommé
- **THEN** ce chemin ne change pas

### Requirement: Enfant limité à une classe
Un enfant déclaré avec `class` SHALL ne donner que les objets de cette classe, ou de ses sous-classes, parmi ceux qu'il atteint.

#### Scenario: Textes sans les libellés d'éléments
- **WHEN** l'arbre de `Labels` du jeu déclare l'enfant `{ "path": "items", "class": "TextLabel" }`, et que la liste contient un `ElementLabel` entre deux `TextLabel`
- **THEN** les enfants de la ligne sont les deux `TextLabel`, dans l'ordre de la liste

### Requirement: Réponse en identifiant
Pour un sélecteur de réponse `Identifier`, « Choisir » SHALL donner l'identifiant de l'objet de la ligne choisie, seul. Une ligne dont l'objet n'a pas d'identifiant SHALL NOT être choisissable, ni la racine. À l'ouverture, la première ligne choisissable qui a pour identifiant la valeur du champ SHALL être dépliée et sélectionnée, quel que soit son niveau.

#### Scenario: Unité choisie
- **WHEN** la boîte montre des grandeurs et leurs unités, et que l'on choisit `degC` sous `temperature`
- **THEN** le champ reçoit `degC`

#### Scenario: Unité actuelle montrée
- **WHEN** le champ vaut `km` à l'ouverture
- **THEN** la ligne `distance` est dépliée, et `km` est sélectionnée

#### Scenario: Valeur inconnue
- **WHEN** le champ vaut `hPa`, qu'aucune ligne ne porte
- **THEN** aucune ligne n'est sélectionnée

### Requirement: Identifiant qui suit un renommage
Quand Appliquer change l'identifiant d'un objet, chaque valeur qui le désigne par un sélecteur de réponse `Identifier` SHALL recevoir le nouvel identifiant, dans la même transaction, sauf si un autre objet choisissable porte l'ancien ou le nouveau.

#### Scenario: Unité de l'application renommée
- **WHEN** l'application déclare l'unité `noeud`, que l'attribut `vitesse` utilise, et qu'on la renomme `kn`
- **THEN** l'unité de `vitesse` devient `kn`
