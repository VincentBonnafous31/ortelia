# label-sync Specification

## Purpose

Tenir les libellés de la configuration à jour avec le modèle édité en mode design : créés, renommés et supprimés avec les éléments qu'ils nomment, et remis d'accord à la demande.

## Requirements

### Requirement: Libellé créé avec le nom d'un élément
Donner son premier nom à une classe, un attribut, une référence ou un littéral du modèle édité SHALL créer son libellé dans la même transaction, avec ce nom pour texte dans la première langue et sans texte dans les autres. Rien n'est créé si l'élément a déjà un libellé, si un libellé non résolu cite déjà ce nom, ou si la configuration n'a pas de langue. Un package, un énuméré, un type de donnée ou une contrainte n'a pas de libellé.

#### Scenario: Attribut ajouté
- **WHEN** dans l'annuaire en mode design, on crée un attribut dans `Personne`, le nomme `surnom`, puis applique
- **THEN** la configuration a un libellé de l'élément `Personne.surnom`, de texte français `surnom`, sans texte anglais, et la révision a augmenté de un

#### Scenario: Libellé qui attendait son élément
- **WHEN** la configuration a un libellé de `Personne.surnom`, qui n'existe pas, et que l'on crée cet attribut
- **THEN** ce libellé le désigne, avec ses textes, et aucun autre n'est créé

#### Scenario: Attribut sans nom
- **WHEN** l'on crée un attribut sans le nommer
- **THEN** la configuration a autant de libellés qu'avant

#### Scenario: Énuméré ajouté
- **WHEN** l'on crée un énuméré et le nomme `Civilite`, puis un littéral et le nomme `MADAME`
- **THEN** un seul libellé est créé, celui de `Civilite.MADAME`

#### Scenario: Application sans configuration des libellés
- **WHEN** la configuration n'a pas d'objet `labels`, et que l'on nomme une classe
- **THEN** la classe est nommée, et aucun libellé n'est créé

### Requirement: Texte qui suit un renommage
Renommer un élément SHALL changer, dans la même transaction, le texte de son libellé dans chaque langue où ce texte est exactement l'ancien nom. Un autre texte SHALL rester inchangé.

#### Scenario: Texte jamais modifié
- **WHEN** le libellé de `Personne.surnom` a pour texte français `surnom`, et que l'on renomme l'attribut en `pseudonyme`
- **THEN** le texte français devient `pseudonyme`

#### Scenario: Texte écrit par l'utilisateur
- **WHEN** l'on renomme `Personne.prenom`, de texte français `Prénom`, en `prenoms`
- **THEN** le libellé désigne `Personne.prenoms`, et son texte français reste `Prénom`

### Requirement: Libellé supprimé avec son élément
Supprimer des éléments du modèle SHALL supprimer dans la même transaction les libellés qui les désignent, eux, leur contenu, ou leur classe par `class`, quelle que soit la réponse sur les autres références. La boîte de confirmation SHALL dire combien de libellés seront supprimés, et SHALL NOT les compter parmi les références.

#### Scenario: Attribut supprimé
- **WHEN** l'on supprime l'attribut `notes` de `Personne`, que seul son libellé désigne
- **THEN** la boîte annonce un libellé supprimé, avec les boutons `Supprimer` et `Annuler`
- **THEN** après confirmation, la configuration n'a plus ce libellé, et la révision a augmenté de un

#### Scenario: Classe et son contenu
- **WHEN** l'on supprime la classe `Personne`, en gardant les identifiants
- **THEN** les libellés de la classe et de tous ses attributs sont supprimés, et les autres références sont non résolues

#### Scenario: Suppression annulée
- **WHEN** l'on annule dans la boîte
- **THEN** aucun libellé n'est supprimé

### Requirement: Contenu de la synchronisation
La boîte « Synchroniser les libellés » SHALL présenter trois groupes, chacun avec son nombre et la liste de ses lignes : les éléments sans libellé, les libellés d'élément qui ne désignent rien ou répètent un libellé précédent, et les textes que rien ne cite. Les éléments sont ceux du modèle édité et des fichiers qu'il importe, sauf les modèles intégrés, dans l'ordre du modèle.

#### Scenario: Annuaire
- **WHEN** l'on ouvre la boîte dans l'annuaire en mode design
- **THEN** le premier groupe a deux lignes, `Racine.annuaire` et `Annuaire.personnes`, et les deux autres sont vides

#### Scenario: Libellé sans élément
- **WHEN** un libellé désigne `Personne.age`, qui n'existe pas
- **THEN** le deuxième groupe a une ligne, `Personne.age`

#### Scenario: Nom ambigu
- **WHEN** un libellé cite `Site.ville`, et que deux packages ont une classe `Site` avec `ville`
- **THEN** la boîte ne propose pas de supprimer ce libellé, que la validation signale

#### Scenario: Configuration en erreur
- **WHEN** la configuration a une erreur, et un texte `essai` que rien ne cite
- **THEN** le troisième groupe montre `essai`

#### Scenario: Attribut hérité
- **WHEN** `Employe` hérite de `Personne`, et que `Personne.nom` a un libellé
- **THEN** le premier groupe ne montre pas `Employe.nom`

### Requirement: Synchronisation appliquée
Chaque groupe non vide SHALL avoir une case : cochée au départ pour les deux premiers, décochée pour les textes inutilisés. « Synchroniser » SHALL créer les libellés manquants, comme à la création d'un élément, et supprimer les libellés en trop des groupes cochés, en une transaction. Il SHALL être désactivé si aucune case n'est cochée. « Annuler » et Échap SHALL ne rien changer.

#### Scenario: Libellés manquants créés
- **WHEN** l'on répond « Synchroniser » dans l'annuaire
- **THEN** la configuration a 23 libellés, `Annuaire.personnes` a pour texte français `personnes`, et la révision a augmenté de un

#### Scenario: Textes inutilisés gardés
- **WHEN** un texte `essai` n'est cité par rien, et que l'on répond « Synchroniser » sans toucher aux cases
- **THEN** le texte `essai` est toujours là

#### Scenario: Libellés de l'annuaire refaits
- **WHEN** l'on supprime tous les libellés d'élément de l'annuaire, applique, puis synchronise
- **THEN** chacun des 19 éléments a un libellé, et la configuration n'a pas d'erreur

#### Scenario: Rien à faire
- **WHEN** les libellés sont d'accord avec le modèle, et que l'on ouvre la boîte
- **THEN** elle dit que les libellés sont à jour, et n'a que le bouton « Fermer »

### Requirement: Synchronisation applicable
L'action `SyncLabels` SHALL s'appliquer dans la fenêtre de design seulement, quand la configuration a au moins une langue, que les modèles se compilent, et que le formulaire montré n'a pas de modification à appliquer. Sinon, son bouton SHALL être désactivé.

#### Scenario: Modèle en erreur
- **WHEN** un attribut du modèle édité est déclaré deux fois
- **THEN** le bouton « Synchroniser… » est désactivé

#### Scenario: Libellés en cours de saisie
- **WHEN** l'on a tapé un texte dans la table des libellés sans appliquer
- **THEN** le bouton est désactivé, et il redevient actif après Appliquer

#### Scenario: Hors de la fenêtre de design
- **WHEN** une application ordinaire cite une action `SyncLabels` dans sa barre de menus
- **THEN** l'entrée est grisée

### Requirement: Affichage de la boîte de synchronisation
L'interface SHALL dessiner la boîte avec une case par groupe non vide, ses lignes dans une zone qui défile, puis ses boutons, et traduire les clics en intentions. Tant qu'elle est ouverte, le reste de la fenêtre SHALL NOT recevoir d'intention.

#### Scenario: Case décochée
- **WHEN** dans un test sans écran, on décoche la seule case cochée
- **THEN** « Synchroniser » est désactivé
