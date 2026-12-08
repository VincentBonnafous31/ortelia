## MODIFIED Requirements

### Requirement: Validation dans l'éditeur
Dans l'éditeur de modèles, un nom qui ne respecte pas le motif `Identifier`, une référence obligatoire vidée par une suppression, et chaque contrainte du métamodèle non respectée (classe super-classe d'elle-même, borne inférieure supérieure à la borne supérieure, nom de package en double, identifiant facultatif) SHALL être signalés sur l'objet fautif, avec leur sévérité : dans le bandeau, sur le champ, et dans l'arbre jusqu'à la racine.

#### Scenario: Nom invalide
- **WHEN** dans l'éditeur, on renomme l'attribut `prenom` de `Personne` en `pré nom` et applique
- **THEN** l'attribut a un problème de motif sur `name`, son champ `name` le donne, son bandeau donne 1 problème, et les lignes de l'attribut, de la classe `Personne`, du package, du modèle et de l'espace de travail ont la marque d'erreur

#### Scenario: Référence obligatoire vidée par une suppression
- **WHEN** dans l'éditeur, on supprime la classe `Personne` en vidant les références, puis on sélectionne la référence `personnes` d'`Annuaire`
- **THEN** le champ `type` de la référence donne un problème de valeur obligatoire, et la barre d'état indique au moins une erreur de validation

#### Scenario: Classe créée sans nom
- **WHEN** dans l'éditeur, on crée une classe dans le package `annuaire`
- **THEN** la classe créée a un problème de valeur obligatoire sur `name`

#### Scenario: Classe super-classe d'elle-même
- **WHEN** dans l'éditeur, on choisit `Personne` comme super-classe de la classe `Personne` et applique
- **THEN** la classe a un problème `ERROR` de la contrainte `cycleHeritage` sur `superClass`, son champ `Super-classe` le donne avec le message `Une classe ne peut pas hériter d'elle-même.`, son bandeau donne 1 erreur, et les lignes de la classe, du package, du modèle et de l'espace de travail ont la marque d'erreur

#### Scenario: Borne inférieure supérieure à la borne supérieure
- **WHEN** dans l'éditeur, on donne à la référence `personnes` d'`Annuaire` la borne inférieure 3 et la borne supérieure 2, et applique
- **THEN** la référence a un problème `ERROR` de la contrainte `bornes` sur `lowerBound`, que son champ `Borne inférieure` donne, et la ligne de la référence a la marque d'erreur

#### Scenario: Deux classes de même nom
- **WHEN** dans l'éditeur, on renomme la classe `Annuaire` en `Personne` et applique
- **THEN** les deux classes `Personne` ont chacune un seul problème, l'identifiant en double, sur `name`

#### Scenario: Identifiant facultatif
- **WHEN** dans l'éditeur, on coche `Identifiant` de l'attribut `prenom` de `Personne` et applique
- **THEN** l'attribut a un problème `WARNING` de la contrainte `identifiantObligatoire`, et la barre d'état indique `⚠ 1 avertissement`

## ADDED Requirements

### Requirement: Contraintes et conditions dans l'éditeur
Sous une contrainte, l'arbre de l'éditeur SHALL montrer sa condition, et sous une condition `And`, `Or`, `Not` ou `Unique`, ses conditions ou ses références de voisinage. Chaque condition SHALL avoir un libellé par genre et l'icône `condition`. Son formulaire, déduit de sa classe, SHALL permettre de la modifier. Une condition sélectionnée se supprime par l'action de suppression du menu contextuel.

#### Scenario: Contrainte du métamodèle
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, et qu'on déplie la classe `Class` puis sa contrainte `cycleHeritage`
- **THEN** sous `Contrainte : cycleHeritage`, l'arbre montre `Non`, et sous lui `Cycle : superClass`, avec l'icône `condition`

#### Scenario: Libellés d'une comparaison
- **WHEN** dans cette copie, on déplie la contrainte `bornes` de `Feature`
- **THEN** l'arbre montre `Ou`, et parmi ses enfants `Comparer : upperBound = -1` et `Comparer : lowerBound ≤ upperBound`

#### Scenario: Libellés en anglais
- **WHEN** la langue courante passe à `en`
- **THEN** les mêmes nœuds sont `Not`, `Cycle: superClass`, `Or` et `Compare: upperBound = -1`

#### Scenario: Sévérité modifiée
- **WHEN** on sélectionne la contrainte `cycleHeritage`, change sa sévérité en `WARNING` et applique
- **THEN** la contrainte a la sévérité `WARNING` dans le document
