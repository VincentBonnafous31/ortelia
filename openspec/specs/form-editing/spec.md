# form-editing Specification

## Purpose

Modifier dans un formulaire l'objet qu'il montre : ses widgets modifient une copie de travail, que l'on applique au document en une seule transaction ou que l'on annule, sans perdre une saisie quand la sélection change.

## Requirements

### Requirement: Copie de travail
Un formulaire qui montre un objet SHALL en tenir une copie de travail : une valeur par champ, celle de l'objet quand il le montre. Ses widgets SHALL montrer et modifier cette copie ; l'objet du document SHALL NOT changer avant Appliquer.

#### Scenario: Modification non appliquée
- **WHEN** la vue `proprietes` de l'annuaire montre `Dupont`, et que l'on remplace son `prenom` par `Marie-Anne` sans appliquer
- **THEN** le champ `prenom` vaut `Marie-Anne`, le `prenom` de `Dupont` dans le document vaut toujours `Marie`, et la révision du document n'a pas changé

#### Scenario: Copie d'un nouvel objet
- **WHEN** la vue `proprietes` montre `Dupont`, sans modification, puis reçoit un événement `Select` de `Martin`
- **THEN** sa copie a les valeurs de `Martin` : le champ `nom` vaut `Martin`

### Requirement: Formulaire sans objet
Un formulaire qui ne montre aucun objet SHALL NOT permettre de saisie : ses widgets sont désactivés, et ses boutons Appliquer et Annuler grisés.

#### Scenario: Annuaire au lancement
- **WHEN** l'annuaire est ouvert, sans sélection
- **THEN** les widgets du formulaire de la vue `proprietes` sont désactivés, et ses boutons Appliquer et Annuler grisés

### Requirement: Saisie d'un texte
Un `TextField` ou un `TextArea` SHALL donner à la copie le texte saisi, tel quel, dès qu'il change. Un `TextArea` SHALL garder les sauts de ligne saisis. Un texte vidé SHALL retirer la valeur de la copie.

#### Scenario: Prénom saisi
- **WHEN** la vue `proprietes` montre `Dupont`, et que le texte du champ `prenom` devient `Marie-Anne`
- **THEN** la copie a `Marie-Anne` pour `prenom`

#### Scenario: Notes sur deux lignes
- **WHEN** le texte de la zone `notes` devient `Ligne 1\nLigne 2`
- **THEN** la copie a `Ligne 1\nLigne 2` pour `notes`

#### Scenario: Prénom vidé
- **WHEN** la vue `proprietes` montre `Dupont`, et que le texte du champ `prenom` devient vide
- **THEN** la copie n'a pas de valeur pour `prenom`

### Requirement: Saisie relue au départ du champ
Le texte saisi dans un `NumberField`, un `DateField` ou un `DateTimeField` SHALL être lu, selon `value-formats`, quand le champ perd le focus ou à Entrée. Lisible, il SHALL donner sa valeur à la copie, et le champ SHALL montrer cette valeur dans son format. Vide, il SHALL retirer la valeur de la copie.

#### Scenario: Taille saisie avec un point
- **WHEN** la langue courante est `fr`, que la vue `proprietes` montre `Dupont`, que l'on saisit `1.7` dans le champ `taille`, puis que le champ perd le focus
- **THEN** la copie a 1.7 pour `taille`, et le champ affiche `1,7`

#### Scenario: Date saisie dans le motif du champ
- **WHEN** la langue courante est `fr`, que l'on saisit `3 avril 1990` dans le champ `date_naissance`, de format `d MMMM yyyy`, puis que l'on appuie sur Entrée
- **THEN** la copie a 1990-04-03 pour `date_naissance`, et le champ affiche `3 avril 1990`

#### Scenario: Nombre d'enfants vidé
- **WHEN** la vue `proprietes` montre `Dupont`, que l'on vide le champ `nombre_enfants`, puis que le champ perd le focus
- **THEN** la copie n'a pas de valeur pour `nombre_enfants`, et le champ est vide

### Requirement: Texte illisible
Un texte saisi qui ne peut pas être lu comme une valeur du type du champ SHALL être abandonné quand le champ perd le focus ou à Entrée : le champ SHALL montrer à nouveau la valeur de la copie, qui ne change pas. Aucun message SHALL NOT être affiché.

#### Scenario: Lettres dans un nombre
- **WHEN** la vue `proprietes` montre `Dupont`, que l'on saisit `abc` dans le champ `nombre_enfants`, puis que le champ perd le focus
- **THEN** le champ affiche `2`, et la copie a toujours 2 pour `nombre_enfants`

#### Scenario: Date impossible
- **WHEN** la langue courante est `fr`, que l'on saisit `31 février 1990` dans le champ `date_naissance`, puis que le champ perd le focus
- **THEN** le champ affiche à nouveau la date de la copie, `12 mars 1985`

### Requirement: Case à cocher
Un clic sur une `CheckBox` SHALL basculer la valeur de la copie : vrai devient faux, faux devient vrai, et une case indéterminée, sans valeur, devient vraie.

#### Scenario: Contact retiré
- **WHEN** la vue `proprietes` montre `Dupont`, dont `contact_autorise` est vrai, et que l'on clique sur sa case
- **THEN** la copie a faux pour `contact_autorise`, et la case est décochée

#### Scenario: Case indéterminée
- **WHEN** l'objet montré n'a pas de valeur pour `contact_autorise`, et que l'on clique sur sa case
- **THEN** la copie a vrai pour `contact_autorise`

### Requirement: Choix d'un littéral
Une `ComboBox` SHALL proposer une entrée vide, puis un littéral par entrée, dans l'ordre de l'énuméré ; choisir un littéral SHALL le donner à la copie, et l'entrée vide SHALL retirer la valeur. Un clic sur un bouton d'un `RadioGroup` SHALL donner son littéral à la copie.

#### Scenario: Situation changée
- **WHEN** la vue `proprietes` montre `Dupont`, et que l'on choisit `Pacsé(e)` dans la liste de `situation`
- **THEN** la copie a `PACSE` pour `situation`, et la liste montre `Pacsé(e)`

#### Scenario: Situation retirée
- **WHEN** la vue `proprietes` montre `Dupont`, et que l'on choisit l'entrée vide de la liste de `situation`
- **THEN** la copie n'a pas de valeur pour `situation`, et la liste est vide

#### Scenario: Bouton radio
- **WHEN** un champ `RadioGroup` de `situation` montre `Dupont`, et que l'on clique sur le bouton `Veuf, veuve`
- **THEN** la copie a `VEUF` pour `situation`, et seul ce bouton est choisi

### Requirement: Date choisie dans le calendrier
Un `DateField` SHALL avoir, à côté de son texte, un bouton qui ouvre le calendrier (voir `date-picker`). Le jour choisi dans le calendrier SHALL devenir la valeur de la copie, et le champ SHALL la montrer dans son format.

#### Scenario: Jour choisi
- **WHEN** la langue courante est `fr`, que la vue `proprietes` montre `Dupont`, que l'on ouvre le calendrier du champ `date_naissance`, puis que l'on choisit le 20 du mois affiché
- **THEN** la copie a 1985-03-20 pour `date_naissance`, et le champ affiche `20 mars 1985`

### Requirement: Boutons Appliquer et Annuler
La vue d'un formulaire SHALL avoir, sous le formulaire et hors de sa zone de défilement, les boutons Appliquer et Annuler. Ils SHALL être actifs dès que la copie diffère de l'objet, ou qu'un champ a une saisie en cours qui diffère du texte de sa valeur, et grisés sinon.

#### Scenario: Boutons grisés sans modification
- **WHEN** la vue `proprietes` montre `Dupont`, sans modification
- **THEN** les boutons Appliquer et Annuler sont grisés

#### Scenario: Boutons actifs pendant une saisie
- **WHEN** la vue `proprietes` montre `Dupont`, et que l'on tape `3` à la place de `2` dans le champ `nombre_enfants`, qui garde le focus
- **THEN** les boutons Appliquer et Annuler sont actifs

#### Scenario: Retour à la valeur de l'objet
- **WHEN** la vue `proprietes` montre `Dupont`, que le texte du champ `prenom` devient `Marie-Anne`, puis de nouveau `Marie`
- **THEN** les boutons Appliquer et Annuler sont grisés

### Requirement: Appliquer
Appliquer SHALL d'abord lire les saisies en cours, comme au départ de leur champ, puis écrire dans l'objet, en une seule transaction du document, les valeurs des champs dont la copie diffère de l'objet, et celles-là seulement. La copie SHALL être ensuite identique à l'objet. Sans différence, Appliquer SHALL NOT créer de transaction.

#### Scenario: Prénom appliqué
- **WHEN** la vue `proprietes` montre `Dupont`, que son `prenom` devient `Marie-Anne` dans la copie, puis que l'on applique
- **THEN** le `prenom` de `Dupont` vaut `Marie-Anne` dans le document, la révision a augmenté de un, la transaction ne contient qu'un changement, celui de `prenom`, et les boutons sont grisés

#### Scenario: Saisie en cours appliquée
- **WHEN** la vue `proprietes` montre `Dupont`, que l'on tape `3` dans le champ `nombre_enfants`, puis que l'on applique sans quitter le champ
- **THEN** le `nombre_enfants` de `Dupont` vaut 3 dans le document

### Requirement: Table mise à jour après Appliquer
Après Appliquer, la table qui montre l'objet SHALL montrer ses nouvelles valeurs à l'image suivante, à sa place dans le tri, en gardant sa sélection.

#### Scenario: Nom modifié dans l'annuaire
- **WHEN** la table `personnes` est triée par `nom`, que l'on y sélectionne `Bernard`, que l'on remplace son `nom` par `Zola` dans le formulaire, puis que l'on applique
- **THEN** à l'image suivante, `Zola` est la dernière ligne de la table, elle est sélectionnée, et le formulaire montre toujours cette personne

### Requirement: Annuler
Annuler SHALL ramener la copie aux valeurs de l'objet et abandonner les saisies en cours, sans transaction.

#### Scenario: Prénom annulé
- **WHEN** la vue `proprietes` montre `Dupont`, que son `prenom` devient `Marie-Anne` dans la copie, puis que l'on annule
- **THEN** le champ `prenom` vaut `Marie`, la révision du document n'a pas changé, et les boutons sont grisés

### Requirement: Modifications non appliquées au changement de sélection
Quand un formulaire dont la copie diffère de l'objet reçoit un événement `Select` qui ne porte pas cet objet seul, il SHALL continuer de montrer sa copie, et une boîte « Modifications non appliquées » SHALL demander Appliquer ou Abandonner.

#### Scenario: Clic sur une autre personne
- **WHEN** la vue `proprietes` montre `Dupont`, que son `prenom` devient `Marie-Anne` dans la copie, puis que l'on clique sur la ligne de `Martin` dans la table
- **THEN** la table a `Martin` pour sélection, la boîte « Modifications non appliquées » est ouverte, et le formulaire montre toujours `Marie-Anne` pour `prenom`

#### Scenario: Sélection effacée
- **WHEN** la copie de `Dupont` est modifiée, puis que le formulaire reçoit un événement `Select` sans objet
- **THEN** la boîte « Modifications non appliquées » est ouverte

### Requirement: Réponse à la boîte des modifications non appliquées
Appliquer, dans la boîte, SHALL appliquer la copie à son objet comme le bouton Appliquer ; Abandonner SHALL l'abandonner, sans transaction. Dans les deux cas, la boîte SHALL se fermer, et le formulaire SHALL montrer ce que portait le dernier événement `Select` reçu.

#### Scenario: Appliquer, puis Martin
- **WHEN** la boîte « Modifications non appliquées » est ouverte après la modification du `prenom` de `Dupont` en `Marie-Anne` et un clic sur `Martin`, et que l'on choisit Appliquer
- **THEN** le `prenom` de `Dupont` vaut `Marie-Anne` dans le document, la boîte est fermée, et le formulaire montre `Martin`

#### Scenario: Abandonner, puis Martin
- **WHEN** la même boîte est ouverte, et que l'on choisit Abandonner
- **THEN** le `prenom` de `Dupont` vaut toujours `Marie` dans le document, la révision n'a pas changé, et le formulaire montre `Martin`

### Requirement: Boîte fermée par une réponse seulement
La boîte « Modifications non appliquées » SHALL NOT se fermer par Échap ni par un clic hors de la boîte : seuls Appliquer et Abandonner la ferment.

#### Scenario: Échap dans la boîte
- **WHEN** dans un test sans écran, la boîte « Modifications non appliquées » est ouverte, et que l'on appuie sur Échap
- **THEN** à l'image suivante, la boîte est toujours ouverte

### Requirement: Copie gardée au changement de langue
Un changement de langue SHALL garder la copie et ses différences avec l'objet. Les valeurs de la copie SHALL être montrées selon les conventions de la nouvelle langue.

#### Scenario: Taille modifiée, puis anglais
- **WHEN** la langue courante est `fr`, que la copie de `Dupont` a 1.75 pour `taille`, puis que l'on passe à `en`
- **THEN** le champ `taille` affiche `1.75`, et les boutons Appliquer et Annuler sont actifs

### Requirement: Copie abandonnée à la fermeture
La fermeture de la fenêtre SHALL NOT appliquer une copie modifiée : elle est abandonnée, sans question.

#### Scenario: Quitter avec une copie modifiée
- **WHEN** la copie de `Dupont` est modifiée, et que la présentation reçoit l'intention de quitter
- **THEN** la révision du document n'a pas changé, et aucune boîte n'est ouverte

### Requirement: Interactions du formulaire traduites en intentions
L'interface SHALL traduire en intentions de la présentation la saisie dans un champ, le départ d'un champ ou Entrée, un clic sur une case, le choix dans une liste ou parmi des boutons radio, l'ouverture du calendrier et le choix d'un jour, et les clics sur Appliquer, Annuler et les boutons de la boîte. Elle SHALL montrer les textes, les valeurs et l'état des boutons que donne la présentation.

#### Scenario: Saisie dans un champ
- **WHEN** dans un test sans écran, la vue `proprietes` montre `Dupont`, que l'on clique dans le champ de libellé `Prénom`, efface son texte et tape `Anne`
- **THEN** le champ vaut `Anne`, et les boutons Appliquer et Annuler sont actifs

#### Scenario: Appliquer depuis l'interface
- **WHEN** dans un test sans écran, après cette saisie, on clique sur le bouton Appliquer
- **THEN** à l'image suivante, la table montre `Anne` dans la ligne de `Dupont`, et le bouton Appliquer est grisé

### Requirement: Objet montré supprimé
Quand l'objet que montre un formulaire est supprimé du document, sa copie de travail SHALL être abandonnée sans boîte « Modifications non appliquées », même si elle différait de l'objet : il n'y a plus d'objet où l'appliquer. Le formulaire SHALL ensuite montrer ce que porte le prochain événement `Select` qu'il reçoit.

#### Scenario: Copie modifiée d'une personne supprimée
- **WHEN** la vue `proprietes` montre `Dupont`, que son `prenom` devient `Marie-Anne` dans la copie, puis que la suppression de `Dupont` est confirmée depuis la table, triée par `nom`
- **THEN** aucune boîte « Modifications non appliquées » n'est ouverte, et le formulaire montre `Durand`, sélectionné à la place de `Dupont`

### Requirement: Création avec une copie modifiée
Une création qui change la sélection SHALL passer par la boîte « Modifications non appliquées », comme un clic sur une autre ligne : la copie de l'objet montré, toujours vivant, peut être appliquée ou abandonnée, et l'objet créé reste dans le document dans les deux cas.

#### Scenario: Ajout pendant une modification
- **WHEN** la vue `proprietes` montre `Dupont`, que son `prenom` devient `Marie-Anne` dans la copie, puis qu'on déclenche l'action `ajouter-personne` dans la table, et qu'on choisit Appliquer dans la boîte
- **THEN** le `prenom` de `Dupont` vaut `Marie-Anne` dans le document, l'annuaire a onze personnes, et le formulaire montre la nouvelle personne

### Requirement: Champ non modifiable
Le champ d'un attribut dont le descripteur déclare `editable: false` (voir `class-presentations`) SHALL montrer la valeur de l'objet, désactivé, dans tout formulaire de la classe, déclaré ou déduit du modèle, même quand un objet est montré. La copie de travail SHALL NOT changer pour cet attribut, même si la présentation reçoit une intention qui le vise, sauf par la réponse d'une boîte de choix quand le descripteur cite aussi un sélecteur (voir `object-chooser`).

#### Scenario: Nom non modifiable
- **WHEN** dans une copie de l'annuaire, la présentation de `Personne` décrit `nom` avec `editable: false`, et que la vue `proprietes` montre `Dupont`
- **THEN** le champ `nom` vaut `Dupont` et il est désactivé, alors que le champ `prenom` est actif

#### Scenario: Intention ignorée
- **WHEN** dans cette copie, la présentation reçoit pour le champ `nom` de `Dupont` une intention de saisie du texte `Durand`
- **THEN** la copie a toujours `Dupont` pour `nom`, et les boutons Appliquer et Annuler restent grisés

#### Scenario: Formulaire déduit
- **WHEN** une copie de l'annuaire ne déclare pas de formulaire pour `Personne`, mais décrit `nom` avec `editable: false`, et que la vue `proprietes` montre `Dupont`
- **THEN** le champ `nom` du formulaire déduit est désactivé

#### Scenario: Champ désactivé dans l'interface
- **WHEN** dans un test sans écran, dans cette copie, la vue `proprietes` montre `Dupont`, et que l'on clique dans le champ de libellé `Nom` puis tape `X`
- **THEN** le champ vaut toujours `Dupont`, et l'interface n'émet aucune intention de saisie

#### Scenario: Valeur choisie dans un champ non modifiable
- **WHEN** dans l'éditeur, la contrainte `facetteMotif` de `DataType` est montrée, et que l'on choisit `pattern` dans la boîte du champ `Chemin` de la ligne `Comparaison`, non modifiable
- **THEN** le champ vaut `pattern`, et le formulaire est modifié

### Requirement: Cibles proposées
La liste ouverte d'une référence non contenante simple SHALL proposer, chacun avec son icône et son libellé :
1. l'identifiant gardé d'une référence non résolue, marqué « (introuvable) », si la copie en a un ;
2. une entrée vide, si la référence est facultative (borne inférieure 0) ;
3. les objets vivants de la classe cible de la référence et de ses sous-classes, toutes sources confondues, sources en lecture seule comprises, dans l'ordre du document (parcours en profondeur des contenances depuis la racine), qui sont visibles depuis l'objet montré.

Un objet est visible depuis l'objet montré si l'un des deux n'est dans aucun modèle d'Ortelia du document, ou si son modèle est celui de l'objet montré ou un modèle que l'un des imports directs de celui-ci désigne (voir `model-analysis`). Dans un document sans modèle d'Ortelia, ou sans correspondance des imports, tout objet est visible. Aucun autre candidat n'est écarté, pas même l'objet montré. La cible actuelle reste montrée dans la liste fermée même si elle n'est pas visible.

#### Scenario: Candidats du type d'un attribut
- **WHEN** l'éditeur de modèles montre l'attribut `taille` de `Personne`, et que l'on ouvre la liste du champ `Type`
- **THEN** elle propose, dans cet ordre et sans entrée vide : `Énuméré : SituationFamiliale`, `Type de donnée : TexteLong`, `Type de base : String`, `Type de base : Int`, `Type de base : Float`, `Type de base : Boolean`, `Type de base : Date` et `Type de base : DateTime`

#### Scenario: Candidats d'une super-classe
- **WHEN** l'éditeur de modèles montre la classe `Personne`, et que l'on ouvre la liste du champ `Super-classe`
- **THEN** elle propose une entrée vide, puis `Classe : Racine`, `Classe : Annuaire` et `Classe : Personne`

#### Scenario: Classes d'un modèle importé proposées
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `editor.model.json`, montre la référence `model` de `Workspace`, et que l'on ouvre la liste du champ `Type`
- **THEN** elle propose les classes `Workspace` et `BaseTypes` du modèle édité, puis les classes du métamodèle importé, dont `Model`

#### Scenario: Classes d'un import d'un import écartées
- **WHEN** le modèle édité importe `rh.model.json`, qui importe `commun.model.json`, et que l'on ouvre la liste du champ `Type` d'une référence du modèle édité
- **THEN** elle propose les classes du modèle édité et de `rh.model.json`, et aucune de `commun.model.json`

### Requirement: Choix d'une cible
Choisir un objet dans la liste d'une référence non contenante simple SHALL en faire la cible de la copie, et l'entrée vide SHALL la vider ; choisir l'entrée de la référence non résolue SHALL NOT rien changer. La copie d'une référence est modifiée, appliquée et annulée comme la valeur d'un attribut : les boutons Appliquer et Annuler, la boîte « Modifications non appliquées » et Appliquer, qui écrit le lien dans la même transaction que les valeurs, en tiennent compte.

#### Scenario: Type choisi puis appliqué
- **WHEN** l'éditeur de modèles montre l'attribut `taille`, que l'on choisit `Type de base : Int` dans la liste du champ `Type`, puis que l'on applique
- **THEN** avant d'appliquer, la référence du document désigne toujours `Float` et les boutons sont actifs ; après, elle désigne `Int`, la révision a augmenté de un, et le nœud de l'attribut devient `Attribut taille : Int`

#### Scenario: Choix annulé
- **WHEN** l'éditeur de modèles montre l'attribut `taille`, que l'on choisit `Type de base : Int`, puis que l'on annule
- **THEN** la liste montre de nouveau `Type de base : Float`, et les boutons sont grisés

#### Scenario: Super-classe choisie puis vidée
- **WHEN** l'éditeur de modèles montre la classe `Personne`, que l'on choisit `Classe : Annuaire` dans la liste du champ `Super-classe` et applique, puis que l'on choisit l'entrée vide et applique
- **THEN** après le premier Appliquer, la classe `Personne` a pour super-classe `Annuaire` ; après le second, elle n'a plus de super-classe

#### Scenario: Référence non résolue remplacée
- **WHEN** après la suppression de la classe `Personne`, l'éditeur montre la référence `personnes` d'`Annuaire`, et que l'on ouvre la liste du champ `Type`
- **THEN** sa première entrée est `Personne (introuvable)`, suivie de `Classe : Racine` et `Classe : Annuaire` ; choisir `Classe : Annuaire` puis appliquer fait désigner `Annuaire` à la référence

#### Scenario: Choix depuis l'interface
- **WHEN** dans un test sans écran, l'éditeur montre l'attribut `taille`, que l'on clique sur la liste du champ `Type`, puis sur l'entrée `Type de base : Int`
- **THEN** l'interface émet l'intention de choisir le type de base `Int`, la liste montre `Type de base : Int` à l'image suivante, et le bouton Appliquer est actif
