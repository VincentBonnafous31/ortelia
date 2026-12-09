## MODIFIED Requirements

### Requirement: Formulaire vide
Sans objet montré, le formulaire SHALL montrer tous ses libellés, titres, séparateurs et textes fixes, sauf ceux des éléments qui déclarent une condition `visible`, masqués tant qu'il n'y a pas d'objet. Chaque widget SHALL y être comme pour un attribut sans valeur : texte vide, case indéterminée, liste vide, aucun bouton radio choisi.

#### Scenario: Annuaire au lancement
- **WHEN** la présentation est créée pour `examples/annuaire`
- **THEN** le formulaire de la vue `proprietes` a ses libellés (`Nom`, `Prénom`, `Taille (m)`…) et le titre `Identité`, et tous ses widgets sont sans valeur

#### Scenario: Formulaire vide avec une condition
- **WHEN** une vue formulaire de la classe `Personne` ne montre aucun objet, et que son formulaire a un champ `notes` qui déclare `visible` si `nom` est renseigné
- **THEN** le champ `notes` est masqué, et les autres champs sont montrés vides

## ADDED Requirements

### Requirement: Élément visible selon sa condition
Un élément d'un formulaire qui déclare une condition `visible` SHALL être montré si cette condition est vraie pour l'objet montré, et masqué sinon. Elle SHALL être évaluée avec la copie de travail de l'objet (voir `form-editing` et `conditions`) : une valeur ou un lien changé dans le formulaire SHALL montrer ou masquer les éléments à l'image suivante, avant Appliquer. Un texte tapé dans un champ SHALL compter au départ du champ seulement, pour que la frappe ne masque pas le champ qui la reçoit.

#### Scenario: Type de base choisi dans le formulaire
- **WHEN** la vue formulaire montre un type de donnée de type de base `String`, et qu'un groupe déclare `visible` si `baseType.name` vaut `Int`
- **THEN** le groupe est masqué ; après le choix de `Int` dans la liste `Type de base`, sans Appliquer, il est montré

#### Scenario: Annuler rétablit la visibilité
- **WHEN** dans la même vue, après le choix de `Int`, on annule la copie de travail
- **THEN** le groupe est de nouveau masqué

#### Scenario: Frappe dans un champ de texte
- **WHEN** un groupe déclare `visible` si `pattern` est renseigné, et qu'on efface tout le texte du champ `pattern` de ce groupe, sans le quitter
- **THEN** le groupe reste montré ; au départ du champ, il est masqué

### Requirement: Visibilité à jour
Une transaction du document qui change l'objet montré, ou un objet atteint par le chemin d'une condition `visible`, SHALL montrer ou masquer les éléments concernés à l'image suivante.

#### Scenario: Changement par une transaction
- **WHEN** la vue montre la personne `Dupont`, qu'un champ déclare `visible` si `nombre_enfants` est renseigné, et qu'une transaction du document donne une valeur à `nombre_enfants` de `Dupont`, qui n'en avait pas
- **THEN** à l'image suivante, le champ est montré

### Requirement: Élément masqué sans place
Un élément masqué SHALL NOT occuper de cellule : les cellules des éléments visibles de sa grille SHALL être placées en flux comme si les éléments masqués n'existaient pas (voir `grid-layout`). Un champ masqué SHALL masquer son libellé et son widget, un groupe masqué tous ses éléments. Une condition `visible` d'un élément contenu dans un groupe masqué n'a pas d'effet visible.

#### Scenario: Champ masqué entre deux champs
- **WHEN** dans une grille de deux colonnes, trois champs sans mise en page se suivent, et que celui du milieu est masqué
- **THEN** le libellé et le widget du troisième champ sont en ligne 1, colonnes 0 et 1, et la grille a deux lignes

#### Scenario: Groupe masqué
- **WHEN** un formulaire a un groupe masqué de trois champs, suivi d'un champ
- **THEN** le champ est en ligne 0, et aucune cellule du groupe ni de ses champs n'est placée

### Requirement: Valeur d'un champ masqué gardée
La visibilité SHALL NOT changer les données : la valeur de l'attribut d'un champ masqué SHALL rester dans l'objet et dans sa copie de travail, être écrite par Appliquer si la copie l'a modifiée, être enregistrée, et compter pour la validation de l'objet.

#### Scenario: Facette masquée après un changement de type de base
- **WHEN** la vue montre un type de donnée de type de base `String` dont le motif est `^[A-Z]`, que le champ du motif est dans un groupe qui déclare `visible` si `baseType.name` vaut `String`, qu'on choisit `Int` comme type de base, ce qui masque le groupe, puis qu'on applique
- **THEN** le type de donnée a le type de base `Int` et garde le motif `^[A-Z]` dans le document

#### Scenario: Problème d'un champ masqué
- **WHEN** un champ masqué montre un attribut obligatoire sans valeur
- **THEN** l'objet a un problème de valeur obligatoire, compté dans le bandeau

### Requirement: Affichage des seuls éléments visibles
L'interface SHALL dessiner les seules cellules que la présentation place, et rien pour un élément masqué. Elle ne calcule pas la visibilité.

#### Scenario: Groupe masqué absent de l'affichage
- **WHEN** dans un test sans écran, la vue formulaire de l'éditeur montre le type de donnée `TexteLong`, de type de base `String`
- **THEN** le champ de libellé `Motif` est présent, et aucun champ de libellé `Minimum` ni `Maximum` n'est présent
