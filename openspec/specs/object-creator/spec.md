# object-creator Specification

## Purpose

Créer un objet dans une boîte, depuis le champ qui doit le désigner, sans quitter le formulaire en cours : l'objet va dans la liste que déclare un créateur, et le champ le choisit.

## Requirements

### Requirement: Ouverture de la boîte de création
Le bouton de création d'un champ (voir `form-view`) SHALL ouvrir la boîte de création de son créateur. Elle a pour titre le libellé du créateur, et elle montre les champs d'un objet neuf de sa classe, avec les valeurs par défaut du modèle. Tant que la boîte est ouverte, le reste de la fenêtre ne reçoit aucune interaction, et ni le document ni la copie de travail du formulaire ne changent.

#### Scenario: Nouveau texte
- **WHEN** dans l'annuaire en mode design, on sélectionne l'action `ajouter-personne`, puis que l'on clique sur le bouton de création du champ `Libellé`
- **THEN** la boîte `Nouveau texte` s'ouvre, avec un champ `Clé` vide et un champ vide par langue, `fr` et `en`

#### Scenario: Document inchangé
- **WHEN** l'on tape `action-essai` dans le champ `Clé` de cette boîte
- **THEN** aucun texte `action-essai` n'est dans le document, et le formulaire de l'action n'est pas modifié

### Requirement: Champs de la boîte de création
La boîte SHALL montrer les champs du formulaire de la classe à créer, pris dans le jeu de présentations du créateur, l'un sous l'autre, chacun avec son libellé. Un contenu au widget `ContentColumns` SHALL y donner un champ par objet que sa référence `by` peut désigner, de libellé celui de cet objet, dans l'ordre du document. Un champ de la boîte SHALL NOT avoir de bouton de choix ni de bouton de création.

#### Scenario: Un champ par langue
- **WHEN** l'application a les langues `fr`, `en` et `es`, appliquées, et que l'on ouvre la boîte `Nouveau texte`
- **THEN** elle a quatre champs : `Clé`, `fr`, `en` et `es`

### Requirement: Création refusée
« Créer » SHALL être grisé tant que l'objet neuf a une erreur : une valeur obligatoire absente, une valeur que son type refuse, un identifiant qui contient un point quand la validation le refuse, ou un nom que porte déjà un autre objet que les mêmes références peuvent désigner. Dès la première saisie dans la boîte, les champs en erreur SHALL être signalés comme dans un formulaire, avec le message de la validation. Une contrainte du modèle qui lit une cible à travers une référence non contenante ne compte pas dans la boîte tant que l'objet neuf a une référence choisie : la validation du document la signale une fois l'objet créé.

#### Scenario: Clé vide
- **WHEN** la boîte `Nouveau texte` vient de s'ouvrir
- **THEN** « Créer » est grisé, et aucun champ n'est signalé en erreur

#### Scenario: Clé déjà prise
- **WHEN** dans l'annuaire en mode design, on tape `annuaire-titre`, clé d'un texte existant, dans le champ `Clé` de la boîte
- **THEN** « Créer » est grisé, et le champ `Clé` est signalé en erreur, avec le message d'un identifiant déjà porté par un autre objet

#### Scenario: Contrainte à travers une référence
- **WHEN** l'objet neuf a une référence choisie, et que sa classe a une contrainte dont la condition lit un attribut de la cible
- **THEN** « Créer » ne dépend pas de cette contrainte

#### Scenario: Clé avec un point
- **WHEN** l'on tape `action.essai` dans le champ `Clé` de la boîte
- **THEN** « Créer » est grisé, et le champ `Clé` est signalé en erreur

#### Scenario: Traduction absente
- **WHEN** l'on tape la clé `action-essai` et le texte français `Essai`, sans texte anglais
- **THEN** « Créer » est actif

### Requirement: Objet créé dans le document
« Créer » SHALL ajouter l'objet à la fin de la liste du créateur, en une seule transaction, avec ses valeurs et ses contenus, sans remplacer les autres objets de cette liste, puis fermer la boîte. Un champ resté vide ne donne ni valeur ni objet. La source qui reçoit l'objet SHALL être modifiée.

#### Scenario: Texte créé dans deux langues
- **WHEN** l'on tape la clé `action-essai`, le texte `Essai` en français et `Trial` en anglais, puis que l'on clique sur « Créer »
- **THEN** la liste des libellés du document finit par un texte `action-essai`, avec ces deux textes, la source de la configuration est modifiée, et la boîte est fermée

#### Scenario: Texte créé dans une langue
- **WHEN** l'on crée un texte avec un texte français et sans texte anglais
- **THEN** le texte du document n'a que son texte français

#### Scenario: Libellés existants gardés
- **WHEN** l'on crée un texte
- **THEN** le titre de la fenêtre désigne toujours le même objet `annuaire-titre`

### Requirement: Objet créé choisi dans le champ
Après la création, le champ qui a ouvert la boîte SHALL désigner l'objet créé, même s'il est non modifiable : une référence le choisit comme dans sa liste, un attribut texte reçoit son identifiant. Ce choix va à la copie de travail, ou au brouillon pour une ligne de contenu : il ne change le document qu'à Appliquer. Les modifications déjà faites dans le formulaire SHALL être gardées.

#### Scenario: Libellé d'une action
- **WHEN** l'on crée le texte `action-essai` depuis le champ `Libellé` de l'action `ajouter-personne`, puis que l'on applique
- **THEN** avant d'appliquer, le champ montre `action-essai` et le document garde l'ancien libellé de l'action ; après, l'action du document désigne `action-essai`

#### Scenario: Saisie en cours gardée
- **WHEN** l'on change l'identifiant de l'action en `ajout`, sans appliquer, puis que l'on crée un texte depuis son champ `Libellé`
- **THEN** le champ de l'identifiant montre toujours `ajout`

#### Scenario: Ligne d'un contenu
- **WHEN** dans l'onglet « Comportement des champs » de la présentation de `Personne`, on ajoute un descripteur et, dans son détail, le texte d'une valeur, sans appliquer, puis que l'on crée un texte depuis le champ `Libellé` de cette ligne
- **THEN** la ligne est toujours là, et son champ `Libellé` montre le texte créé

#### Scenario: Attribut texte
- **WHEN** l'on crée le texte `contrainte-essai` depuis le champ `Message` d'une contrainte
- **THEN** le champ `Message` vaut `contrainte-essai`

### Requirement: Objet créé gardé
Annuler ensuite le formulaire SHALL laisser dans le document l'objet créé : seul le choix du champ est abandonné.

#### Scenario: Formulaire annulé après la création
- **WHEN** l'on crée le texte `action-essai` depuis le champ `Libellé` d'une action, puis que l'on annule le formulaire
- **THEN** l'action garde son ancien libellé, et le texte `action-essai` est dans les libellés, avec le problème d'un texte que rien ne cite

### Requirement: Annuler la boîte de création
« Annuler » ou la touche Échap SHALL fermer la boîte sans rien créer ni changer. Un clic hors de la boîte SHALL la laisser ouverte, avec ce qui y est saisi.

#### Scenario: Annuler
- **WHEN** l'on tape une clé et un texte dans la boîte, puis que l'on clique sur « Annuler »
- **THEN** la boîte est fermée, le document et le formulaire n'ont pas changé

#### Scenario: Clic hors de la boîte
- **WHEN** l'on tape une clé dans la boîte, puis que l'on clique hors d'elle
- **THEN** la boîte est toujours ouverte, avec cette clé

### Requirement: Affichage de la boîte de création
L'interface SHALL dessiner la boîte devant la fenêtre : son titre, ses champs avec les widgets d'un formulaire, puis « Créer » et « Annuler ». Le premier champ SHALL avoir le focus à l'ouverture, et chaque interaction SHALL devenir une intention.

#### Scenario: Saisie au clavier
- **WHEN** la boîte `Nouveau texte` vient de s'ouvrir et que l'on tape `essai`
- **THEN** le champ `Clé` vaut `essai`

#### Scenario: Clic sur « Créer »
- **WHEN** « Créer » est actif et que l'on clique dessus
- **THEN** l'interface émet l'intention qui crée l'objet
