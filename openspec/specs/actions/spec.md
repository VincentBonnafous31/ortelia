# actions Specification

## Purpose

Proposer dans les widgets les actions déclarées dans `app.json`, créer ou supprimer des objets, et décider, d'après la définition de chaque action et la sélection, quand elle s'applique : bandeau de la table, menu contextuel, raccourcis, confirmation d'une suppression, sélection après l'action.

## Requirements

### Requirement: Bandeau de la table
Une table dont le widget déclare `toolbar` SHALL montrer, sur la ligne de son filtre et avant lui, ses entrées dans l'ordre de `toolbar` (voir `menus`) : un bouton par entrée `Item`, avec le libellé de son action dans la langue courante, un trait vertical par `MenuSeparator`, un bouton déroulant par `Menu`. Un bouton SHALL être grisé quand son action ne s'applique pas. Une table sans `toolbar` SHALL NOT avoir de bouton.

#### Scenario: Bandeau de l'annuaire
- **WHEN** l'annuaire est ouvert en français, sans sélection
- **THEN** la table `personnes` montre les boutons `Ajouter une personne`, actif, puis `Supprimer`, grisé

#### Scenario: Bouton actif après une sélection
- **WHEN** on clique sur la ligne de `Dupont` dans la table `personnes`
- **THEN** le bouton `Supprimer` est actif

### Requirement: Menu contextuel
Un clic droit dans une table ou un arbre dont le widget déclare `contextMenu` SHALL ouvrir un menu qui montre, dans l'ordre de `contextMenu`, les seules entrées dont l'action s'applique à la sélection, avec leur libellé dans la langue courante, ses sous-menus et ses séparateurs élagués (voir `menus`). Si aucune ne s'applique, ou si le widget ne déclare pas `contextMenu`, aucun menu ne s'ouvre. En mode design, celles de la disposition SHALL suivre (voir `layout-editor`).

#### Scenario: Menu de l'annuaire dans l'arbre
- **WHEN** on fait un clic droit sur la ligne `Annuaire` de l'arbre
- **THEN** un menu s'ouvre avec la seule entrée `Ajouter une personne`

#### Scenario: Menu d'une personne dans l'arbre
- **WHEN** on fait un clic droit sur la ligne `Dupont` de l'arbre
- **THEN** un menu s'ouvre avec la seule entrée `Supprimer`

#### Scenario: Pas de menu sur la racine
- **WHEN** on fait un clic droit sur la ligne `Racine` de l'arbre
- **THEN** aucun menu ne s'ouvre

#### Scenario: Racine en mode design
- **WHEN** l'annuaire est en mode design, et qu'on fait un clic droit sur la ligne `Racine` de l'arbre
- **THEN** un menu s'ouvre avec les seuls niveaux de la disposition, sans séparateur

### Requirement: Clic droit sur une ligne
Un clic droit sur une ligne non sélectionnée SHALL d'abord la sélectionner seule, comme un clic, puis ouvrir le menu contextuel. Un clic droit sur une ligne déjà sélectionnée SHALL garder la sélection. Un clic droit hors des lignes SHALL ouvrir le menu sur la sélection actuelle.

#### Scenario: Ligne non sélectionnée
- **WHEN** `Dupont` est seul sélectionné dans la table, et qu'on fait un clic droit sur la ligne de `Martin`
- **THEN** `Martin` est seul sélectionné, le formulaire montre `Martin`, et le menu contextuel est ouvert

#### Scenario: Ligne d'une sélection multiple
- **WHEN** `Dupont` et `Martin` sont sélectionnés dans la table, et qu'on fait un clic droit sur la ligne de `Martin`
- **THEN** `Dupont` et `Martin` sont toujours sélectionnés, et le menu contextuel est ouvert

### Requirement: Création applicable dans une table
Une action `Create` proposée par une table SHALL viser l'objet qui tient la liste de la table : elle s'applique quand cet objet existe et que la référence n'est pas pleine, quelle que soit la sélection. Dans une table qui rassemble plusieurs listes, l'objet visé SHALL être celui qui tient la liste des lignes sélectionnées, quand il est le même pour toutes. Sans cet objet (un objet du chemin de la table manque, ou une table qui déclare `from` est vide faute d'objet de départ, des listes rassemblées sans ligne sélectionnée, ou avec des lignes de listes différentes), elle SHALL NOT s'appliquer.

#### Scenario: Table de l'annuaire
- **WHEN** l'annuaire est ouvert, avec ou sans personne sélectionnée
- **THEN** l'action `ajouter-personne` s'applique dans la table `personnes`

#### Scenario: Mesure ajoutée au capteur reçu
- **WHEN** la table `mesures`, qui part de `Capteur`, propose l'action `ajouter-releve`, et qu'on sélectionne le capteur `T1` dans l'arbre, puis une station
- **THEN** l'action s'applique et ajoute un relevé à `T1`, puis elle ne s'applique plus

#### Scenario: Annuaire absent
- **WHEN** l'annuaire a été supprimé du document
- **THEN** l'action `ajouter-personne` ne s'applique pas dans la table `personnes`, et son bouton est grisé

#### Scenario: Intervention ajoutée à la station de la ligne
- **WHEN** la table des interventions de toutes les stations propose l'action `ajouter-panne`, qu'une intervention de la station `Aigoual` est sélectionnée, et qu'on déclenche l'action
- **THEN** la panne est ajoutée à la fin des interventions de l'Aigoual, et sa ligne est sélectionnée

#### Scenario: Aucune ligne, ou deux stations
- **WHEN** aucune intervention n'est sélectionnée, ou que les lignes sélectionnées sont de deux stations
- **THEN** l'action ne s'applique pas, et son bouton est grisé

### Requirement: Création applicable dans un arbre
Une action `Create` proposée par un arbre SHALL viser l'objet sélectionné : elle s'applique quand la sélection est un seul objet, de la classe `owner` de l'action ou d'une de ses sous-classes, et que sa référence `reference` n'est pas pleine.

#### Scenario: Annuaire sélectionné
- **WHEN** `Annuaire` est seul sélectionné dans l'arbre
- **THEN** l'action `ajouter-personne` s'applique dans l'arbre

#### Scenario: Autre classe
- **WHEN** `Racine` est seule sélectionnée dans l'arbre
- **THEN** l'action `ajouter-personne` ne s'applique pas dans l'arbre

#### Scenario: Plusieurs objets
- **WHEN** `Annuaire` et `Dupont` sont sélectionnés dans l'arbre
- **THEN** l'action `ajouter-personne` ne s'applique pas dans l'arbre

### Requirement: Référence pleine
Une référence de contenance SHALL être pleine quand c'est une référence simple qui contient déjà un objet, ou une liste qui a atteint sa borne supérieure. Une action `Create` qui vise une référence pleine SHALL NOT s'appliquer.

#### Scenario: Référence simple remplie
- **WHEN** un arbre propose une action `Create` de `owner` `Racine`, de `reference` `annuaire` et de `class` `Annuaire`, et que `Racine`, dont l'annuaire existe, est seule sélectionnée
- **THEN** l'action ne s'applique pas

### Requirement: Objet créé
Une action `Create` SHALL créer, en une seule transaction du document, un objet de la classe `class` de l'action dans la référence visée, avec les seules valeurs par défaut de sa classe (voir `default-values`). Dans une table, il SHALL être placé juste après le dernier objet sélectionné dans l'ordre de la liste, ou à la fin sans sélection. Dans un arbre, il SHALL être placé à la fin de la référence.

#### Scenario: Après la personne sélectionnée
- **WHEN** `Martin` est seul sélectionné dans la table, et qu'on déclenche l'action `ajouter-personne`
- **THEN** la liste de l'annuaire a onze personnes, la troisième est la nouvelle, sans aucune valeur, et la révision du document a augmenté de un

#### Scenario: Sans sélection
- **WHEN** rien n'est sélectionné dans la table, et qu'on déclenche l'action `ajouter-personne`
- **THEN** la nouvelle personne est la onzième de la liste

#### Scenario: Depuis l'arbre
- **WHEN** `Annuaire` est seul sélectionné dans l'arbre, et qu'on déclenche l'action `ajouter-personne`
- **THEN** la nouvelle personne est la onzième de la liste

#### Scenario: Valeurs par défaut dans la même transaction
- **WHEN** l'attribut `contact_autorise` de `Personne` déclare `"defaultValue": "true"`, et qu'on déclenche l'action `ajouter-personne`
- **THEN** la révision du document a augmenté de un, et la dernière transaction du journal contient la création de la personne et la valeur de `contact_autorise`

### Requirement: Objet créé depuis une table
Après une création depuis une table, la table SHALL effacer ses filtres, ceux de ses colonnes et le filtre préparé compris, sélectionner seul l'objet créé, défiler jusqu'à sa ligne, et envoyer sa sélection sur son canal d'envoi. L'objet créé SHALL être placé dans la table selon son tri.

#### Scenario: Personne créée dans l'annuaire
- **WHEN** l'annuaire est trié par `nom`, `Martin` est sélectionné, et qu'on déclenche l'action `ajouter-personne` dans la table
- **THEN** la nouvelle personne est seule sélectionnée, sa ligne est la dernière (valeur absente en dernier) et visible, le formulaire la montre avec un champ `Nom` vide, et l'arbre la sélectionne

#### Scenario: Filtre effacé
- **WHEN** la table est filtrée sur `dup`, et qu'on déclenche l'action `ajouter-personne`
- **THEN** le filtre est vide, le compteur indique `11 / 11`, et la ligne de la nouvelle personne est surlignée

#### Scenario: Filtre d'une colonne effacé
- **WHEN** la table ne garde que `MARIE` pour `situation`, et qu'on déclenche l'action `ajouter-personne`
- **THEN** `situation` n'est plus filtrée, et la ligne de la nouvelle personne est montrée

#### Scenario: Filtre préparé enlevé
- **WHEN** le filtre préparé `maries` est choisi, et qu'on déclenche l'action `ajouter-personne`
- **THEN** « Toutes les lignes » est choisi, et la ligne de la nouvelle personne est montrée

### Requirement: Objet créé depuis un arbre
Après une création depuis un arbre, l'arbre SHALL déplier l'objet qui contient l'objet créé, sélectionner seul l'objet créé, défiler jusqu'à sa ligne, et envoyer sa sélection sur son canal d'envoi.

#### Scenario: Personne créée sous l'annuaire replié
- **WHEN** l'annuaire est replié dans l'arbre et seul sélectionné, et qu'on déclenche l'action `ajouter-personne`
- **THEN** l'annuaire est déplié, la ligne de la nouvelle personne, de libellé `Personne`, est la dernière de l'arbre, surlignée et visible, la table la sélectionne, et le formulaire la montre

### Requirement: Suppression applicable
Une action `Delete` SHALL s'appliquer quand la sélection du widget n'est pas vide, ne contient pas la racine, et, si l'action déclare `class`, ne contient que des objets de cette classe ou de ses sous-classes. Elle SHALL NOT s'appliquer à un objet d'une liste dont le descripteur déclare `removable: false` dans le jeu de présentations du widget (voir `app-config`) ; l'objet qui tient la liste se supprime toujours, avec elle.

#### Scenario: Personnes sélectionnées
- **WHEN** `Dupont` et `Martin` sont sélectionnés dans la table
- **THEN** l'action `supprimer-personne` s'applique

#### Scenario: Classe différente
- **WHEN** `Annuaire` et `Dupont` sont sélectionnés dans l'arbre
- **THEN** l'action `supprimer-personne` ne s'applique pas

#### Scenario: Racine sélectionnée
- **WHEN** un arbre propose une action `Delete` sans `class`, et que `Racine` est sélectionnée
- **THEN** l'action ne s'applique pas

#### Scenario: Liste dont les objets ne se suppriment pas
- **WHEN** dans une application d'essai, la présentation de `Station` déclare `{ "path": "capteurs", "removable": false }`, et qu'un capteur est sélectionné, seul ou avec un autre objet
- **THEN** l'action `Delete` ne s'applique pas ; elle s'applique à la station seule

#### Scenario: Sélection vide
- **WHEN** rien n'est sélectionné dans la table
- **THEN** l'action `supprimer-personne` ne s'applique pas

### Requirement: Confirmation d'une suppression
Une action `Delete` déclenchée SHALL d'abord ouvrir une boîte de confirmation (voir `ui-texts`), sans rien changer au document. Quand aucune référence non contenante ne désigne un objet supprimé (voir « Références qui désignent les objets supprimés »), **Supprimer** SHALL supprimer, en une seule transaction, les objets sélectionnés et leurs descendants. **Annuler** ou Échap SHALL fermer la boîte sans rien supprimer.

#### Scenario: Suppression confirmée
- **WHEN** `Dupont` est seul sélectionné dans la table, qu'on déclenche l'action `supprimer-personne`, puis qu'on choisit Supprimer
- **THEN** la liste de l'annuaire a neuf personnes, sans `Dupont`, et la révision du document a augmenté de un

#### Scenario: Boîte ouverte
- **WHEN** `Dupont` est seul sélectionné dans la table, et qu'on déclenche l'action `supprimer-personne`
- **THEN** la boîte de confirmation est ouverte, et la révision du document n'a pas changé

#### Scenario: Suppression annulée
- **WHEN** la boîte de confirmation de la suppression de `Dupont` est ouverte, et qu'on choisit Annuler
- **THEN** la boîte est fermée, `Dupont` est toujours dans l'annuaire, et la révision du document n'a pas changé

#### Scenario: Échap
- **WHEN** dans un test sans écran, la boîte de confirmation est ouverte, et qu'on appuie sur Échap
- **THEN** à l'image suivante, la boîte est fermée, et rien n'est supprimé

### Requirement: Sélection après une suppression dans une table
Après une suppression depuis une table, la table SHALL sélectionner seule la première ligne visible qui suit la dernière ligne supprimée, sinon la dernière ligne visible qui la précède, sinon rien, et SHALL envoyer cette sélection sur son canal d'envoi.

#### Scenario: Ligne suivante
- **WHEN** l'annuaire est trié par `nom`, `Dupont` et `Durand` sont sélectionnés, et que leur suppression est confirmée
- **THEN** `Garcia` est seul sélectionné, et le formulaire montre `Garcia`

#### Scenario: Dernière ligne
- **WHEN** l'annuaire est trié par `nom`, `Robert`, la dernière ligne, est seul sélectionné, et que sa suppression est confirmée
- **THEN** `Richard` est seul sélectionné

#### Scenario: Toutes les lignes
- **WHEN** les dix personnes sont sélectionnées, et que leur suppression est confirmée
- **THEN** rien n'est sélectionné, et le formulaire est vide

### Requirement: Sélection après une suppression dans un arbre
Après une suppression depuis un arbre, l'arbre SHALL sélectionner seul, par rapport au dernier objet supprimé dans l'ordre de l'arbre, le premier frère suivant non supprimé, sinon le dernier frère précédent non supprimé, sinon son plus proche ancêtre non supprimé, et SHALL envoyer cette sélection sur son canal d'envoi.

#### Scenario: Frère suivant
- **WHEN** `Martin` est seul sélectionné dans l'arbre, et que sa suppression est confirmée
- **THEN** `Bernard` est seul sélectionné dans l'arbre, la table et le formulaire

#### Scenario: Dernier enfant
- **WHEN** `Garcia`, la dernière personne de l'annuaire, est seule sélectionnée dans l'arbre, et que sa suppression est confirmée
- **THEN** `Lefebvre` est seul sélectionné

#### Scenario: Plus de frère
- **WHEN** les dix personnes sont sélectionnées dans l'arbre, et que leur suppression est confirmée
- **THEN** `Annuaire` est seul sélectionné

### Requirement: Raccourci d'une action
Le raccourci d'une action `Create` ou `Delete` SHALL la déclencher quand une table ou un arbre qui la propose, dans une entrée de son bandeau ou de son menu contextuel, sous-menus compris, a le focus, et que l'action s'applique. Dans tout autre cas, et en particulier quand le focus est dans un champ de saisie, ce raccourci SHALL NOT déclencher d'action.

#### Scenario: Suppr dans la table
- **WHEN** on clique sur la ligne de `Dupont` dans la table, puis qu'on presse Suppr
- **THEN** la boîte de confirmation de la suppression de `Dupont` est ouverte

#### Scenario: Suppr dans un champ du formulaire
- **WHEN** le formulaire montre `Dupont`, que le champ `Nom` a le focus, et qu'on presse Suppr
- **THEN** aucune boîte de confirmation n'est ouverte

#### Scenario: Action qui ne s'applique pas
- **WHEN** on clique sur la ligne `Racine` de l'arbre, puis qu'on presse Ctrl+N
- **THEN** le document n'a pas changé

#### Scenario: Action d'un sous-menu
- **WHEN** dans un éditeur de modèles d'essai, dont l'action `nouvel-attribut` déclare le raccourci `Ctrl+Shift+A` et est rangée dans un sous-menu du menu contextuel de l'arbre, on clique sur la ligne de la classe `Personne`, puis qu'on presse Ctrl+Maj+A
- **THEN** la classe `Personne` a un attribut de plus

### Requirement: Raccourci montré
Le raccourci d'une action SHALL être montré, dans la langue courante (voir `ui-texts`), à droite de son entrée dans la barre de menus et dans le menu contextuel, et dans l'infobulle de son bouton dans le bandeau.

#### Scenario: Menu de la table en français
- **WHEN** on fait un clic droit sur la ligne de `Dupont` dans la table
- **THEN** le menu a les entrées `Ajouter une personne`, de raccourci `Ctrl+N`, et `Supprimer`, de raccourci `Suppr`

#### Scenario: Barre de menus en français
- **WHEN** l'annuaire est ouvert en français
- **THEN** l'entrée `Enregistrer` du menu `Fichier` a pour raccourci `Ctrl+S`

### Requirement: Aucune action pendant une boîte
Tant qu'une boîte est ouverte au-dessus de la fenêtre, le système SHALL NOT déclencher d'action, ni par un bouton, ni par un menu, ni par un raccourci.

#### Scenario: Ctrl+N pendant la boîte des modifications non appliquées
- **WHEN** la boîte « Modifications non appliquées » est ouverte, et que l'action `ajouter-personne` est demandée
- **THEN** le document n'a pas changé

### Requirement: Interactions des actions traduites en intentions
L'interface SHALL traduire un clic sur un bouton du bandeau, un choix dans le menu contextuel, dans un bouton déroulant ou dans un sous-menu, ou un raccourci, en demande de l'action pour sa vue, un choix dans la barre de menus en demande de l'action de la fenêtre, un clic droit sur une ligne en demande de clic droit sur cette ligne, et les boutons de la boîte de confirmation en réponses. Elle SHALL NOT créer ni supprimer d'objet elle-même.

#### Scenario: Bouton du bandeau
- **WHEN** dans un test sans écran, on clique sur le bouton `Ajouter une personne` du bandeau de la table
- **THEN** l'interface émet une demande de l'action `ajouter-personne` pour la vue `personnes`

#### Scenario: Clic droit dans l'arbre
- **WHEN** dans un test sans écran, on fait un clic droit sur la ligne `Annuaire` de l'arbre
- **THEN** l'interface émet une demande de clic droit sur la deuxième ligne de l'arbre

### Requirement: Ajouter et supprimer dans l'annuaire
Dans l'annuaire, on SHALL pouvoir ajouter une personne depuis la table ou l'arbre, la renseigner dans le formulaire, supprimer une ou plusieurs personnes, et les retrouver ainsi à l'ouverture suivante après l'enregistrement. Chaque création et chaque suppression rend l'application modifiée.

#### Scenario: Ajout renseigné puis enregistré
- **WHEN** dans un test sans écran, l'annuaire est ouvert depuis une copie, on clique sur `Ajouter une personne`, on saisit `Zola` dans le champ `Nom`, on applique, puis on enregistre par Ctrl+S
- **THEN** le titre de la fenêtre a perdu son astérisque, et l'annuaire rouvert a onze personnes, dont `Zola`

#### Scenario: Suppression enregistrée
- **WHEN** l'annuaire est ouvert depuis une copie, `Dupont` et `Martin` sont supprimés, puis on enregistre
- **THEN** l'annuaire rouvert a huit personnes, sans `Dupont` ni `Martin`

#### Scenario: Astérisque après une création
- **WHEN** l'annuaire est ouvert sans modification, et qu'on déclenche l'action `ajouter-personne`
- **THEN** le titre de la fenêtre commence par un astérisque

### Requirement: Objet d'une source simple non supprimable
Une action `Delete` SHALL NOT s'appliquer quand la sélection contient l'objet d'une source dont la cible est une référence simple : comme la racine, cet objet porte tout le fichier de la source, qui ne peut pas être vide.

#### Scenario: Modèle de l'éditeur
- **WHEN** l'arbre de l'éditeur propose une action `Delete` sans `class`, et que le nœud `Modèle`, objet de la source `modele` de cible `/model`, est sélectionné
- **THEN** l'action ne s'applique pas, et le menu contextuel de la ligne propose seulement les entrées `Nouvel import` et `Nouveau package`

### Requirement: Références qui désignent les objets supprimés
À l'ouverture de la boîte, le système SHALL chercher les références non contenantes qui désignent l'un des objets à supprimer ou l'un de leurs descendants, en ne gardant que celles portées par un objet qui n'est pas lui-même supprimé. Une référence est comptée une fois, quel que soit le nombre de ses entrées qui désignent des objets supprimés, dans l'ordre du document des objets qui les portent, puis dans l'ordre des références de leur classe.

#### Scenario: Classe utilisée
- **WHEN** dans l'éditeur de modèles, on déclenche la suppression de la classe `Personne`
- **THEN** une seule référence est trouvée : `type`, portée par la référence `personnes` de la classe `Annuaire`

#### Scenario: Références portées par des objets supprimés
- **WHEN** dans l'éditeur de modèles, on déclenche la suppression du package `annuaire`
- **THEN** aucune référence n'est trouvée, car toutes celles qui désignent ses classes, son énuméré et son type de donnée sont portées par ses descendants

#### Scenario: Plusieurs objets supprimés
- **WHEN** dans l'éditeur de modèles, les classes `Annuaire` et `Personne` sont sélectionnées, et qu'on déclenche leur suppression
- **THEN** une seule référence est trouvée : `type`, portée par la référence `annuaire` de la classe `Racine`

#### Scenario: Modèle sans référence non contenante
- **WHEN** dans l'annuaire, on déclenche la suppression de `Dupont`
- **THEN** aucune référence n'est trouvée, et la boîte a les boutons `Supprimer` et `Annuler`

### Requirement: Trois choix quand des objets sont désignés
Quand au moins une référence trouvée est portée par un objet hors des sources en lecture seule, la boîte SHALL proposer trois réponses : **Supprimer et vider les références**, **Supprimer et garder les identifiants**, et **Annuler**. Les deux premières SHALL supprimer, en une seule transaction, les objets sélectionnés et leurs descendants, et différer seulement par ce que deviennent les références trouvées. Annuler ou Échap SHALL fermer la boîte sans rien changer.

#### Scenario: Annuler
- **WHEN** dans l'éditeur de modèles, la boîte de la suppression de la classe `Personne` est ouverte, et qu'on choisit Annuler
- **THEN** la boîte est fermée, la classe `Personne` existe, la référence `personnes` la désigne toujours, et la révision du document n'a pas changé

#### Scenario: Références toutes en lecture seule
- **WHEN** dans l'application d'essai des références, dont les articles sont lus d'une source en lecture seule, on déclenche la suppression du type `Texte`, désigné par l'article `a`
- **THEN** la boîte cite la référence de `a`, et a pour boutons `Supprimer` et `Annuler`, car les deux réponses qui suppriment feraient la même chose

#### Scenario: Une seule transaction
- **WHEN** dans l'éditeur de modèles, on supprime la classe `Personne` en vidant les références
- **THEN** la révision du document a augmenté de un

### Requirement: Supprimer en vidant les références
**Supprimer et vider les références** SHALL, dans la transaction de la suppression, vider chaque référence simple trouvée et retirer de chaque liste trouvée les entrées qui désignent un objet supprimé, en enregistrant ces changements dans le journal (voir `change-tracking`). Une référence portée par un objet d'une source en lecture seule SHALL NOT être vidée : elle devient non résolue (voir `read-only-sources`).

#### Scenario: Référence simple vidée
- **WHEN** dans l'éditeur de modèles, on supprime la classe `Personne` en vidant les références
- **THEN** la référence `personnes` d'`Annuaire` existe toujours, et son `type` est vide

#### Scenario: Entrée retirée d'une liste
- **WHEN** dans l'application d'essai des références, l'article `a` a pour `type` `String` et pour `uses` `Texte` et `String`, et qu'on supprime le type `String` en vidant les références
- **THEN** le `type` de `a` est vide, et ses `uses` ne désignent plus que `Texte`

#### Scenario: Source de l'objet qui désigne modifiée
- **WHEN** dans l'application d'essai des références, où les types et les articles sont dans deux sources, on supprime le type `Texte`, désigné par un article, en vidant les références
- **THEN** les deux sources sont modifiées, et l'article enregistré n'a plus `Texte` dans ses `uses`

### Requirement: Supprimer en gardant les identifiants
**Supprimer et garder les identifiants** SHALL laisser chaque référence trouvée non résolue, avec l'identifiant de sa cible au moment de la suppression (voir `object-references`), sans changement de cette référence dans le journal.

#### Scenario: Référence gardée non résolue
- **WHEN** dans l'éditeur de modèles, on supprime la classe `Personne` en gardant les identifiants
- **THEN** le `type` de la référence `personnes` d'`Annuaire` est non résolu avec l'identifiant `Personne`

#### Scenario: Source de l'objet qui désigne inchangée
- **WHEN** dans l'application d'essai des références, où les types et les articles sont dans deux sources, on supprime le type `Texte`, désigné par un article, en gardant les identifiants
- **THEN** seule la source des types est modifiée

### Requirement: Réponses de la boîte à trois choix traduites en intentions
L'interface SHALL traduire chacun des trois boutons de la boîte en la réponse correspondante, et SHALL NOT supprimer ni vider de référence elle-même.

#### Scenario: Bouton Supprimer et vider les références
- **WHEN** dans un test sans écran, la boîte de la suppression de la classe `Personne` de l'éditeur est ouverte, et qu'on clique sur `Supprimer et vider les références`
- **THEN** l'interface émet la réponse qui supprime en vidant les références

#### Scenario: Bouton Supprimer et garder les identifiants
- **WHEN** dans un test sans écran, la même boîte est ouverte, et qu'on clique sur `Supprimer et garder les identifiants`
- **THEN** l'interface émet la réponse qui supprime en gardant les identifiants

### Requirement: Actions de la fenêtre
Une action `SaveAll` SHALL enregistrer les sources modifiées, comme Enregistrer (voir `data-saving`), et s'appliquer quand l'application a des modifications non enregistrées. Une action `Quit` SHALL émettre la demande de fermeture (voir `unsaved-changes`) et toujours s'appliquer. Elles ne dépendent d'aucune sélection, et SHALL se comporter de même, citées dans la barre de menus, un bandeau ou un menu contextuel.

#### Scenario: Enregistrer depuis un menu contextuel
- **WHEN** une application cite l'action `SaveAll` dans le menu contextuel de la table `personnes`, que le prénom de `Dupont` est modifié et appliqué, puis qu'on choisit cette entrée
- **THEN** l'application n'a plus de modification non enregistrée

#### Scenario: Rien à enregistrer
- **WHEN** la même application est ouverte sans modification, et qu'on fait un clic droit sur la ligne de `Dupont`
- **THEN** le menu contextuel ne montre pas l'entrée de l'action `SaveAll`

### Requirement: Raccourci d'une action de la fenêtre
Le raccourci d'une action de la fenêtre (`SaveAll`, `Quit`, ou une action de source qui nomme sa source) citée par au moins une entrée SHALL la déclencher, quel que soit le widget qui a le focus, champ de saisie compris, quand elle s'applique et qu'aucune boîte ni aucune demande de fichier n'est ouverte.

#### Scenario: Ctrl+S dans un champ
- **WHEN** dans un test sans écran de l'annuaire, le prénom de `Dupont` est modifié et appliqué, que le champ `Nom` a le focus, et qu'on tape Ctrl+S
- **THEN** l'interface émet l'intention Enregistrer

#### Scenario: Raccourci de Quitter
- **WHEN** une application déclare l'action `Quit` avec le raccourci `Ctrl+Q`, citée dans son menu `Fichier`, et qu'on tape Ctrl+Q
- **THEN** la demande de fermeture est émise

#### Scenario: Action citée nulle part
- **WHEN** une application déclare l'action `Quit` avec le raccourci `Ctrl+Q`, sans aucune entrée qui la cite, et qu'on tape Ctrl+Q
- **THEN** rien ne se passe

#### Scenario: Ctrl+O dans l'éditeur
- **WHEN** dans un test sans écran de l'éditeur d'essai, on tape Ctrl+O
- **THEN** l'interface émet l'intention de l'action `ouvrir-modele`

### Requirement: Actions de source de la fenêtre
Une action de source qui nomme sa source (clé `source`) SHALL être une action de la fenêtre : elle agit sur cette source, s'applique selon son état (voir `data-sources`), ne dépend d'aucune sélection, et se comporte de même citée dans la barre de menus, un bandeau ou un menu contextuel.

#### Scenario: Recharger depuis la barre
- **WHEN** l'éditeur d'essai est ouvert, et qu'on choisit « Fichier > Recharger le modèle »
- **THEN** le modèle est relu depuis son fichier, quelle que soit la sélection de l'arbre

### Requirement: Actions de source citées par un widget
Une action de source sans clé `source`, citée par le bandeau ou le menu contextuel d'un widget, SHALL agir sur la source déduite de la sélection de ce widget (voir `data-sources`), et son raccourci SHALL agir quand ce widget a le focus, comme celui d'une action `Create` ou `Delete`.

#### Scenario: Recharger depuis le menu de la table
- **WHEN** une copie de l'annuaire cite dans le menu contextuel de sa table une action `ReloadSource` sans `source`, que le prénom de `Dupont` est modifié et appliqué, qu'on fait un clic droit sur `Dupont`, choisit cette entrée, puis Ne pas enregistrer
- **THEN** `Dupont` a de nouveau son prénom du fichier

### Requirement: Premier champ d'un objet créé
Après une création par une action `Create`, le premier champ modifiable du formulaire qui montre l'objet créé SHALL prendre le focus, une seule fois. Un formulaire qui montre un autre objet SHALL NOT le prendre, et une simple sélection non plus.

#### Scenario: Personne ajoutée puis nommée
- **WHEN** dans un test sans écran de l'annuaire, on clique sur `Ajouter une personne`, puis qu'on tape `Martin` sans autre clic
- **THEN** le champ `Nom` a le focus, et son texte est `Martin`

#### Scenario: Vue formulaire sans classe
- **WHEN** la vue formulaire ne déclare pas de classe et n'a encore rien montré, et qu'on ajoute une personne
- **THEN** le champ `Nom` a le focus

#### Scenario: Champ suivi d'un bouton
- **WHEN** en mode design, on crée une fenêtre, dont le premier champ, `Titre`, est une liste suivie d'un bouton `+`
- **THEN** la liste a le focus, et non le bouton

#### Scenario: Création avec une copie modifiée
- **WHEN** le formulaire a des modifications non appliquées, qu'on ajoute une personne, puis qu'on répond à la boîte de les abandonner
- **THEN** le formulaire montre la nouvelle personne, et son champ `Nom` a le focus

#### Scenario: Personne sélectionnée
- **WHEN** l'on ouvre l'annuaire, puis que l'on sélectionne `Dupont`
- **THEN** la présentation ne demande pas le focus pour le formulaire
