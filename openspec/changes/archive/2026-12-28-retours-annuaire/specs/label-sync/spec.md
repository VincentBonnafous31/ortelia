## MODIFIED Requirements

### Requirement: Libellé créé avec le nom d'un élément
Donner son premier nom à une classe, un attribut, une référence ou un littéral du modèle édité SHALL créer son libellé dans la même transaction, avec ce nom pour texte dans chaque langue. Rien n'est créé si l'élément a déjà un libellé, si un libellé non résolu cite déjà ce nom, ou si la configuration n'a pas de langue. Un package, un énuméré, un type de donnée ou une contrainte n'a pas de libellé.

#### Scenario: Attribut ajouté
- **WHEN** dans l'annuaire en mode design, on crée un attribut dans `Personne`, le nomme `surnom`, puis applique
- **THEN** la configuration a un libellé de l'élément `Personne.surnom`, de texte `surnom` en français et en anglais, et la révision a augmenté de un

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
- **WHEN** le libellé de `Personne.surnom` a pour texte `surnom` en français et en anglais, et que l'on renomme l'attribut en `pseudonyme`
- **THEN** les deux textes deviennent `pseudonyme`

#### Scenario: Texte écrit par l'utilisateur
- **WHEN** l'on renomme `Personne.prenom`, de texte français `Prénom`, en `prenoms`
- **THEN** le libellé désigne `Personne.prenoms`, et son texte français reste `Prénom`

### Requirement: Synchronisation appliquée
Chaque groupe non vide SHALL avoir une case : cochée au départ pour les deux premiers, décochée pour les textes inutilisés. « Synchroniser » SHALL créer les libellés manquants, comme à la création d'un élément, et supprimer les libellés en trop des groupes cochés, en une transaction. Il SHALL être désactivé si aucune case n'est cochée. « Annuler » et Échap SHALL ne rien changer.

#### Scenario: Libellés manquants créés
- **WHEN** l'on répond « Synchroniser » dans l'annuaire
- **THEN** la configuration a 23 libellés, `Annuaire.personnes` a pour texte `personnes` dans les deux langues, et la révision a augmenté de un

#### Scenario: Textes inutilisés gardés
- **WHEN** un texte `essai` n'est cité par rien, et que l'on répond « Synchroniser » sans toucher aux cases
- **THEN** le texte `essai` est toujours là

#### Scenario: Libellés de l'annuaire refaits
- **WHEN** l'on supprime tous les libellés d'élément de l'annuaire, applique, puis synchronise
- **THEN** chacun des 19 éléments a un libellé, et la configuration n'a pas d'erreur

#### Scenario: Rien à faire
- **WHEN** les libellés sont d'accord avec le modèle, et que l'on ouvre la boîte
- **THEN** elle dit que les libellés sont à jour, et n'a que le bouton « Fermer »
