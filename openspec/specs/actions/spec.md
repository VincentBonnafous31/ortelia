# actions Specification

## Purpose

Proposer dans les widgets les actions déclarées dans `app.json`, créer ou supprimer des objets, et décider, d'après la définition de chaque action et la sélection, quand elle s'applique : bandeau de la table, menu contextuel, raccourcis, confirmation d'une suppression, sélection après l'action.

## Requirements

### Requirement: Bandeau de la table
Une table dont le widget déclare `toolbar` SHALL montrer, sur la ligne de son filtre et avant lui, un bouton par action citée, dans l'ordre de `toolbar`, avec le libellé de l'action dans la langue courante. Un bouton SHALL être grisé quand son action ne s'applique pas. Une table sans `toolbar` SHALL NOT avoir de bouton.

#### Scenario: Bandeau de l'annuaire
- **WHEN** l'annuaire est ouvert en français, sans sélection
- **THEN** la table `personnes` montre les boutons `Ajouter une personne`, actif, puis `Supprimer`, grisé

#### Scenario: Bouton actif après une sélection
- **WHEN** on clique sur la ligne de `Dupont` dans la table `personnes`
- **THEN** le bouton `Supprimer` est actif

### Requirement: Menu contextuel
Un clic droit dans une table ou un arbre dont le widget déclare `contextMenu` SHALL ouvrir un menu qui montre, dans l'ordre de `contextMenu`, les seules actions citées qui s'appliquent à la sélection, avec leur libellé dans la langue courante. Si aucune ne s'applique, ou si le widget ne déclare pas `contextMenu`, aucun menu ne s'ouvre.

#### Scenario: Menu de l'annuaire dans l'arbre
- **WHEN** on fait un clic droit sur la ligne `Annuaire` de l'arbre
- **THEN** un menu s'ouvre avec la seule entrée `Ajouter une personne`

#### Scenario: Menu d'une personne dans l'arbre
- **WHEN** on fait un clic droit sur la ligne `Dupont` de l'arbre
- **THEN** un menu s'ouvre avec la seule entrée `Supprimer`

#### Scenario: Pas de menu sur la racine
- **WHEN** on fait un clic droit sur la ligne `Racine` de l'arbre
- **THEN** aucun menu ne s'ouvre

### Requirement: Clic droit sur une ligne
Un clic droit sur une ligne non sélectionnée SHALL d'abord la sélectionner seule, comme un clic, puis ouvrir le menu contextuel. Un clic droit sur une ligne déjà sélectionnée SHALL garder la sélection. Un clic droit hors des lignes SHALL ouvrir le menu sur la sélection actuelle.

#### Scenario: Ligne non sélectionnée
- **WHEN** `Dupont` est seul sélectionné dans la table, et qu'on fait un clic droit sur la ligne de `Martin`
- **THEN** `Martin` est seul sélectionné, le formulaire montre `Martin`, et le menu contextuel est ouvert

#### Scenario: Ligne d'une sélection multiple
- **WHEN** `Dupont` et `Martin` sont sélectionnés dans la table, et qu'on fait un clic droit sur la ligne de `Martin`
- **THEN** `Dupont` et `Martin` sont toujours sélectionnés, et le menu contextuel est ouvert

### Requirement: Création applicable dans une table
Une action `Create` proposée par une table SHALL viser l'objet qui tient la liste de la table : elle s'applique quand cet objet existe et que la référence n'est pas pleine, quelle que soit la sélection. Sans cet objet (un objet du chemin de la table manque), elle SHALL NOT s'appliquer.

#### Scenario: Table de l'annuaire
- **WHEN** l'annuaire est ouvert, avec ou sans personne sélectionnée
- **THEN** l'action `ajouter-personne` s'applique dans la table `personnes`

#### Scenario: Annuaire absent
- **WHEN** l'annuaire a été supprimé du document
- **THEN** l'action `ajouter-personne` ne s'applique pas dans la table `personnes`, et son bouton est grisé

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
Une action `Create` SHALL créer, en une seule transaction du document, un objet de la classe `class` de l'action, sans aucune valeur, dans la référence visée. Dans une table, l'objet SHALL être placé juste après le dernier objet sélectionné dans l'ordre de la liste, ou à la fin de la liste sans sélection. Dans un arbre, il SHALL être placé à la fin de la référence.

#### Scenario: Après la personne sélectionnée
- **WHEN** `Martin` est seul sélectionné dans la table, et qu'on déclenche l'action `ajouter-personne`
- **THEN** la liste de l'annuaire a onze personnes, la troisième est la nouvelle, sans aucune valeur, et la révision du document a augmenté de un

#### Scenario: Sans sélection
- **WHEN** rien n'est sélectionné dans la table, et qu'on déclenche l'action `ajouter-personne`
- **THEN** la nouvelle personne est la onzième de la liste

#### Scenario: Depuis l'arbre
- **WHEN** `Annuaire` est seul sélectionné dans l'arbre, et qu'on déclenche l'action `ajouter-personne`
- **THEN** la nouvelle personne est la onzième de la liste

### Requirement: Objet créé depuis une table
Après une création depuis une table, la table SHALL effacer son filtre s'il en a un, sélectionner seul l'objet créé, défiler jusqu'à sa ligne, et envoyer sa sélection sur son canal d'envoi. L'objet créé SHALL être placé dans la table selon son tri.

#### Scenario: Personne créée dans l'annuaire
- **WHEN** l'annuaire est trié par `nom`, `Martin` est sélectionné, et qu'on déclenche l'action `ajouter-personne` dans la table
- **THEN** la nouvelle personne est seule sélectionnée, sa ligne est la dernière (valeur absente en dernier) et visible, le formulaire la montre avec un champ `Nom` vide, et l'arbre la sélectionne

#### Scenario: Filtre effacé
- **WHEN** la table est filtrée sur `dup`, et qu'on déclenche l'action `ajouter-personne`
- **THEN** le filtre est vide, le compteur indique `11 / 11`, et la ligne de la nouvelle personne est surlignée

### Requirement: Objet créé depuis un arbre
Après une création depuis un arbre, l'arbre SHALL déplier l'objet qui contient l'objet créé, sélectionner seul l'objet créé, défiler jusqu'à sa ligne, et envoyer sa sélection sur son canal d'envoi.

#### Scenario: Personne créée sous l'annuaire replié
- **WHEN** l'annuaire est replié dans l'arbre et seul sélectionné, et qu'on déclenche l'action `ajouter-personne`
- **THEN** l'annuaire est déplié, la ligne de la nouvelle personne, de libellé `Personne`, est la dernière de l'arbre, surlignée et visible, la table la sélectionne, et le formulaire la montre

### Requirement: Suppression applicable
Une action `Delete` SHALL s'appliquer quand la sélection du widget n'est pas vide, ne contient pas la racine, et, si l'action déclare `class`, ne contient que des objets de cette classe ou de ses sous-classes.

#### Scenario: Personnes sélectionnées
- **WHEN** `Dupont` et `Martin` sont sélectionnés dans la table
- **THEN** l'action `supprimer-personne` s'applique

#### Scenario: Classe différente
- **WHEN** `Annuaire` et `Dupont` sont sélectionnés dans l'arbre
- **THEN** l'action `supprimer-personne` ne s'applique pas

#### Scenario: Racine sélectionnée
- **WHEN** un arbre propose une action `Delete` sans `class`, et que `Racine` est sélectionnée
- **THEN** l'action ne s'applique pas

#### Scenario: Sélection vide
- **WHEN** rien n'est sélectionné dans la table
- **THEN** l'action `supprimer-personne` ne s'applique pas

### Requirement: Confirmation d'une suppression
Une action `Delete` déclenchée SHALL d'abord ouvrir une boîte de confirmation (voir `ui-texts`), sans rien changer au document. **Supprimer** SHALL supprimer, en une seule transaction, les objets sélectionnés et leurs descendants. **Annuler** ou Échap SHALL fermer la boîte sans rien supprimer.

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
Le raccourci d'une action SHALL la déclencher quand une table ou un arbre qui la propose, dans son bandeau ou son menu contextuel, a le focus, et que l'action s'applique. Dans tout autre cas, et en particulier quand le focus est dans un champ de saisie, le raccourci SHALL NOT déclencher d'action.

#### Scenario: Suppr dans la table
- **WHEN** on clique sur la ligne de `Dupont` dans la table, puis qu'on presse Suppr
- **THEN** la boîte de confirmation de la suppression de `Dupont` est ouverte

#### Scenario: Suppr dans un champ du formulaire
- **WHEN** le formulaire montre `Dupont`, que le champ `Nom` a le focus, et qu'on presse Suppr
- **THEN** aucune boîte de confirmation n'est ouverte

#### Scenario: Action qui ne s'applique pas
- **WHEN** on clique sur la ligne `Racine` de l'arbre, puis qu'on presse Ctrl+N
- **THEN** le document n'a pas changé

### Requirement: Raccourci montré
Le raccourci d'une action SHALL être montré, dans la langue courante (voir `ui-texts`), à droite de son entrée dans le menu contextuel, et dans l'infobulle de son bouton dans le bandeau.

#### Scenario: Menu de la table en français
- **WHEN** on fait un clic droit sur la ligne de `Dupont` dans la table
- **THEN** le menu a les entrées `Ajouter une personne`, de raccourci `Ctrl+N`, et `Supprimer`, de raccourci `Suppr`

### Requirement: Aucune action pendant une boîte
Tant qu'une boîte est ouverte au-dessus de la fenêtre, le système SHALL NOT déclencher d'action, ni par un bouton, ni par un menu, ni par un raccourci.

#### Scenario: Ctrl+N pendant la boîte des modifications non appliquées
- **WHEN** la boîte « Modifications non appliquées » est ouverte, et que l'action `ajouter-personne` est demandée
- **THEN** le document n'a pas changé

### Requirement: Interactions des actions traduites en intentions
L'interface SHALL traduire un clic sur un bouton du bandeau, un choix dans le menu contextuel ou un raccourci en demande de l'action pour sa vue, un clic droit sur une ligne en demande de clic droit sur cette ligne, et les boutons de la boîte de confirmation en réponses. Elle SHALL NOT créer ni supprimer d'objet elle-même.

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
- **THEN** l'action ne s'applique pas, et le menu contextuel de la ligne propose seulement `Nouveau package`
