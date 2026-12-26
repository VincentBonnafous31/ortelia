# Spec Delta

## ADDED Requirements

### Requirement: Formulaire d'un contenu
Un champ de contenu au widget `ContentForm` SHALL montrer, sous son libellé, le formulaire complet de l'objet de sa référence : la grille de sa classe, groupes, onglets et conditions `visible` compris, et ses contenus selon leurs widgets. Ce formulaire est celui de la présentation de la classe ou, à défaut, celui déduit du modèle, avec ses références de contenance comme dans une ligne. Il occupe toute la ligne de la grille.

#### Scenario: Section de table
- **WHEN** l'annuaire est en mode design, et que l'on montre l'onglet « Table » de `Présentation : Personne`
- **THEN** le formulaire de la section montre deux tables, `Colonnes` et `Tri`, avec leurs en-têtes

#### Scenario: Formulaire déduit
- **WHEN** dans une application d'essai, un champ `ContentForm` désigne un objet dont la classe n'a pas de formulaire déclaré, avec un attribut et une référence de contenance
- **THEN** il montre le champ de cet attribut, puis les lignes de cette référence

### Requirement: Contenu créé ou retiré par sa case
Quand la référence d'un champ `ContentForm` n'accepte qu'une classe concrète, son libellé SHALL être une case à cocher, cochée si la référence a un objet. La cocher SHALL créer cet objet dans la copie de travail, la décocher le retirer avec son contenu. Elle SHALL être désactivée sans objet montré et pour une source en lecture seule.

#### Scenario: Case cochée
- **WHEN** une référence simple est vide, et que l'on coche la case de son champ
- **THEN** le formulaire de l'objet créé est montré, et le document n'a pas changé

#### Scenario: Case décochée
- **WHEN** l'on décoche la case d'un contenu qui a dix objets sous lui, puis que l'on applique
- **THEN** le document n'a plus ni l'objet ni ce qu'il contenait, et sa révision a augmenté de un

#### Scenario: Sans objet
- **WHEN** le formulaire ne montre aucun objet
- **THEN** la case est décochée et désactivée, sans formulaire sous elle

### Requirement: Classe d'un contenu montré en formulaire
Quand la référence d'un champ `ContentForm` accepte plusieurs classes concrètes, son libellé SHALL être suivi de la liste des classes d'une ligne, avec son entrée vide, à la place de la case. En choisir une SHALL agir comme dans une ligne (voir « Changement de classe d'une ligne »), et montrer le formulaire de cette classe.

#### Scenario: Autre classe
- **WHEN** l'objet montré par un champ `ContentForm` passe d'une classe à une autre qui a le même attribut `nom`
- **THEN** le formulaire de la seconde classe est montré, avec la valeur de `nom`

### Requirement: Tables d'un formulaire contenu
Une table montrée dans le formulaire d'un contenu SHALL avoir son filtre, son tri, sa ligne sélectionnée et son détail à elle, comme dans le formulaire de l'objet montré. Ils SHALL être gardés quand le contenu est modifié et quand il est appliqué, et perdus quand un autre objet est montré.

#### Scenario: Ligne sélectionnée gardée par Appliquer
- **WHEN** l'on sélectionne la deuxième colonne d'une table de présentation, change sa largeur, puis applique
- **THEN** la deuxième colonne est encore sélectionnée, et son détail montré

#### Scenario: Deux tables de même référence
- **WHEN** dans une application d'essai, deux champs `ContentForm` montrent deux objets de même classe, dont le formulaire a une table, et que l'on filtre celle du premier
- **THEN** la table du second montre toutes ses lignes

### Requirement: Formulaire d'un contenu dans une ligne
Dans la ligne d'un contenu et dans le détail d'une table, un champ au widget `ContentForm` SHALL se montrer en lignes, comme sans widget.

#### Scenario: Objet montré en ligne
- **WHEN** la classe d'un objet montré dans une ligne de contenu a un formulaire dont un champ a le widget `ContentForm`
- **THEN** ce contenu se montre en lignes, en retrait sous la ligne de l'objet

### Requirement: Problèmes d'un contenu montré en formulaire
Les problèmes de l'objet d'un champ `ContentForm` SHALL encadrer ses champs, comme ceux de l'objet montré, et compter dans le bandeau. Ceux qui portent sur l'objet entier, ou sur la référence vide, SHALL encadrer sa case, ou la liste de ses classes.

#### Scenario: Champ obligatoire vide
- **WHEN** une valeur obligatoire manque à l'objet d'un champ `ContentForm`
- **THEN** le champ de cette valeur est encadré, et le bandeau compte un problème

#### Scenario: Référence obligatoire vide
- **WHEN** l'on décoche la case d'une référence obligatoire
- **THEN** la case est encadrée, avec le message de la valeur obligatoire

### Requirement: Affichage du formulaire d'un contenu
L'interface SHALL dessiner ce formulaire dans un cadre dont le titre est la case, ou le libellé et la liste des classes, et traduire leurs gestes en intentions. Elle SHALL NOT calculer quel formulaire montrer.

#### Scenario: Clic sur la case
- **WHEN** dans un test sans écran, on clique sur la case d'un champ `ContentForm` dont la référence est vide
- **THEN** l'interface émet l'intention qui crée l'objet, et rien d'autre

## MODIFIED Requirements

### Requirement: Champs d'une ligne
Après la liste des classes, une ligne SHALL montrer à la suite les champs du formulaire de la classe de son objet (voir `form-view`), chacun par son libellé puis son widget, groupes et onglets compris, sans séparateur, ni texte fixe, ni titre, et selon leur condition `visible`. Dans une ligne, le formulaire déduit d'une classe SHALL avoir aussi un champ par référence de contenance, héritées comprises, dans l'ordre du modèle ; un tel champ n'a pas de libellé, et ses lignes suivent celle de l'objet.

#### Scenario: Ligne d'une comparaison
- **WHEN** la contrainte `bornes` est sélectionnée dans cette copie
- **THEN** la première ligne `Comparaison` montre `Chemin` de valeur `upperBound`, `Opérateur` de valeur `=` et `Valeur` de valeur `-1`

#### Scenario: Ligne d'une négation
- **WHEN** la contrainte `bornes` est sélectionnée dans cette copie
- **THEN** la première ligne `Non` ne montre aucun champ, et la ligne `Valeur renseignée`, de chemin `lowerBound`, la suit au niveau suivant

### Requirement: Contenu en table dans une ligne
Un champ au widget `ContentTable` SHALL se montrer en table dans le formulaire de l'objet montré, et dans celui d'un contenu au widget `ContentForm`. Dans la ligne d'un autre contenu, le même champ SHALL se montrer en lignes, comme sans widget.

#### Scenario: Objet montré en ligne
- **WHEN** la classe d'un objet montré dans une ligne de contenu a un formulaire dont un champ a le widget `ContentTable`
- **THEN** ce contenu se montre en lignes, en retrait sous la ligne de l'objet
