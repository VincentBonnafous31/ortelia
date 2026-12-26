# presentation-editor Specification

## Purpose

Régler dans un seul formulaire de la fenêtre de design comment une application présente les objets d'une classe : son libellé, son icône, ses enfants dans l'arbre, sa table et les descripteurs de ses propriétés.

## Requirements

### Requirement: Formulaire d'une présentation
Dans la fenêtre de design, le formulaire d'une présentation, qu'elle soit de l'application ou d'un jeu, SHALL montrer sa classe, choisie dans une liste ou dans la boîte de choix des classes, puis quatre onglets : « Libellé / Icône / Arbre », « Formulaire », « Table » et « Comportement des champs ». Le premier SHALL montrer les sections libellé, icône et arbre l'une sous l'autre, le deuxième la section formulaire, le troisième la section table, chacune par le formulaire complet de sa classe (voir `form-contents`).

#### Scenario: Présentation de l'annuaire
- **WHEN** l'annuaire est en mode design, et que l'on sélectionne `Présentation : Personne`
- **THEN** son formulaire montre la classe `Personne` et quatre onglets, dont le premier est courant, avec les cases `Libellé` et `Icône` cochées et la case `Arbre` décochée

#### Scenario: Onglet de la table
- **WHEN** l'on choisit ensuite l'onglet « Table »
- **THEN** il montre la case `Table` cochée, les colonnes de la table, puis ses critères de tri

#### Scenario: Présentation d'un jeu
- **WHEN** l'on sélectionne une présentation d'un jeu de présentations
- **THEN** son formulaire a les mêmes onglets

#### Scenario: Onglets en anglais
- **WHEN** la langue courante est `en`
- **THEN** les onglets sont `Label / Icon / Tree`, `Form`, `Table` et `Field behavior`

### Requirement: Section déclarée par sa case
Cocher la case d'une section SHALL la créer, vide, dans la copie de travail ; la décocher SHALL la retirer avec son contenu. L'application n'est changée que par Appliquer. Une section qui n'est pas cochée est absente de `app.json` : la classe prend celle d'une classe mère, ou ce qui se déduit du modèle (voir `class-presentations`).

#### Scenario: Table retirée
- **WHEN** dans une copie de l'annuaire en mode design, on décoche la case `Table` de la présentation de `Personne`, puis applique
- **THEN** la présentation n'a plus de section table, et la table de la fenêtre principale a une colonne par attribut de `Personne`

#### Scenario: Case décochée par erreur
- **WHEN** l'on décoche la case `Table`, puis que l'on clique sur Annuler
- **THEN** la case est cochée, et les colonnes sont celles d'avant

#### Scenario: Arbre rendu au modèle
- **WHEN** l'on décoche la case `Arbre` de `Présentation : Racine`, puis que l'on applique
- **THEN** la configuration n'a pas d'erreur, et l'arbre de la fenêtre principale montre toujours l'annuaire, déduit du modèle

#### Scenario: Section encore vide
- **WHEN** l'on coche la case `Libellé` de `Présentation : Racine`, puis que l'on applique
- **THEN** cette case est encadrée d'une erreur, qui disparaît quand un texte est choisi puis appliqué

### Requirement: Présentation faite sans appliquer entre-temps
Une présentation nouvelle SHALL pouvoir être remplie en une seule fois : sa classe choisie, sans appliquer, est celle que connaissent les boîtes de choix de ses sections et les conditions de ses règles.

#### Scenario: Présentation refaite
- **WHEN** dans une copie de l'annuaire en mode design dont la présentation de `Personne` a été supprimée, on en crée une, choisit la classe `Personne`, coche `Libellé` et choisit le chemin `nom`, coche `Table` et ajoute une colonne au chemin `prenom`, choisi dans sa boîte, puis applique une seule fois
- **THEN** la configuration n'a pas d'erreur, l'arbre de la fenêtre principale nomme les personnes par leur nom, et sa table a la seule colonne `Prénom`

### Requirement: Propriétés d'une présentation en table
L'onglet « Comportement des champs » SHALL montrer les descripteurs de propriété en table, avec les en-têtes « Chemin », « Modifiable », « Sélecteur » et « Créateur ». Sous elle, le détail du descripteur sélectionné SHALL montrer ses valeurs décrites.

#### Scenario: Champ rendu non modifiable
- **WHEN** dans une copie de l'annuaire en mode design, on ajoute un descripteur à `Personne`, choisit `inscription` pour chemin, met « Modifiable » à faux, puis applique
- **THEN** le champ de `inscription` est désactivé dans le formulaire de la fenêtre principale

### Requirement: Onglet gardé d'une présentation à l'autre
L'onglet montré pour une présentation SHALL être montré aussi pour la suivante.

#### Scenario: Tables comparées
- **WHEN** l'onglet « Table » de `Présentation : Personne` est montré, et que l'on sélectionne `Présentation : Annuaire`
- **THEN** l'onglet « Table » est montré, sa case décochée

### Requirement: Formulaire à onglets construit sans JSON
La fenêtre de design SHALL permettre de déclarer des onglets dans un formulaire comme un groupe, dans l'onglet « Formulaire » : un nœud par élément `Tabs` et par onglet, le titre d'un onglet choisi ou créé dans ses réglages, et ses éléments ajoutés sous lui, sans appliquer entre-temps.

#### Scenario: Onglets ajoutés au formulaire de l'annuaire
- **WHEN** dans une copie de l'annuaire en mode design, on retire le champ `notes` du formulaire de `Personne`, y crée un élément `Tabs`, deux onglets avec leur titre, un champ `notes` dans le premier et un texte fixe dans le second, puis applique une seule fois
- **THEN** la configuration n'a pas d'erreur, et le formulaire de la fenêtre principale montre ces deux onglets, avec `notes` dans le premier

### Requirement: Onglet du formulaire
L'onglet « Formulaire » SHALL montrer la case de la section formulaire, puis ses éléments en arbre (voir `content-tree`) : groupes, éléments `Tabs` et onglets y sont dépliables, et le bouton « Champs manquants » ajoute un champ par attribut et par référence non contenante de la classe, héritées comprises, qu'aucun champ ne montre. Sous l'arbre et les réglages de l'élément sélectionné SHALL venir les colonnes de la grille, en table.

#### Scenario: Formulaire refait en une fois
- **WHEN** dans une copie de l'annuaire en mode design, on décoche puis recoche la case `Formulaire` de `Personne`, ajoute les champs manquants, ajoute un groupe avec son titre et y fait entrer deux champs, puis applique une seule fois
- **THEN** la configuration n'a pas d'erreur, et le formulaire de la fenêtre principale montre ce groupe avec ses deux champs, et les autres champs hors de lui

#### Scenario: Références contenantes laissées à l'arbre
- **WHEN** l'on ajoute les champs manquants au formulaire de `Annuaire`, qui n'a que la référence de contenance `personnes`
- **THEN** aucun champ n'est ajouté : le bouton est désactivé

#### Scenario: Chemin choisi dans les réglages
- **WHEN** l'on ajoute un champ et que l'on ouvre la boîte de choix de son chemin, sans avoir appliqué
- **THEN** elle montre les propriétés de la classe de la présentation

#### Scenario: Formulaire enregistré et rouvert
- **WHEN** l'on enregistre ce formulaire et que l'on rouvre l'application
- **THEN** l'arbre montre les mêmes éléments, aux mêmes places

### Requirement: Formulaire rangé à la souris
Dans l'onglet « Formulaire » d'une présentation, les éléments SHALL se ranger par glisser-déposer (voir `content-tree`), et la fenêtre principale SHALL montrer le résultat dès Appliquer.

#### Scenario: Formulaire de `Personne` rangé
- **WHEN** dans une copie de l'annuaire en mode design, on dépose deux champs de `Personne` dans un onglet, on en ressort un, puis que l'on applique
- **THEN** le formulaire de la fenêtre principale montre un champ dans l'onglet et l'autre hors de lui, et `app.json` enregistré puis rouvert donne le même formulaire
