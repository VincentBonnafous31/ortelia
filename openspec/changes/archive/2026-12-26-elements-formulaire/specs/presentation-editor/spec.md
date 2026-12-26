# Delta : presentation-editor

## ADDED Requirements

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

## MODIFIED Requirements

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

### Requirement: Formulaire à onglets construit sans JSON
La fenêtre de design SHALL permettre de déclarer des onglets dans un formulaire comme un groupe, dans l'onglet « Formulaire » : un nœud par élément `Tabs` et par onglet, le titre d'un onglet choisi ou créé dans ses réglages, et ses éléments ajoutés sous lui, sans appliquer entre-temps.

#### Scenario: Onglets ajoutés au formulaire de l'annuaire
- **WHEN** dans une copie de l'annuaire en mode design, on retire le champ `notes` du formulaire de `Personne`, y crée un élément `Tabs`, deux onglets avec leur titre, un champ `notes` dans le premier et un texte fixe dans le second, puis applique une seule fois
- **THEN** la configuration n'a pas d'erreur, et le formulaire de la fenêtre principale montre ces deux onglets, avec `notes` dans le premier
