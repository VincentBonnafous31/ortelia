# label-editor Specification

## Purpose

Décrire l'édition des langues et des libellés d'une application dans la fenêtre de design : un seul nœud, un formulaire, et une table d'une ligne par libellé et d'une colonne par langue.

## Requirements

### Requirement: Nœud des libellés
Sous « Application », l'arbre SHALL avoir un seul nœud pour les langues et les libellés, « Libellés » en français et « Labels » en anglais, sans enfant.

#### Scenario: Nœud de l'annuaire
- **WHEN** l'annuaire est en mode design
- **THEN** l'arbre a un nœud `Libellés`, sans triangle, et aucun nœud pour une langue ou un libellé

### Requirement: Formulaire des libellés
Le formulaire du nœud « Libellés » SHALL montrer les langues en table, une ligne par langue, puis tous les libellés en table, avec un filtre. La table des libellés SHALL avoir, dans l'ordre, la colonne « Libellé » (l'élément du modèle, ou la clé du texte), une colonne par langue, d'en-tête son code, et la colonne « Classe » (celle d'un libellé d'élément). Elle SHALL se trier par ses en-têtes.

#### Scenario: Libellés de l'annuaire
- **WHEN** l'on sélectionne `Libellés` dans l'annuaire en mode design
- **THEN** le formulaire a deux langues, `fr` et `en`, et une table de 21 libellés, de colonnes « Libellé », « fr », « en » et « Classe »
- **THEN** la ligne de `Personne.nom` a `Nom` sous « fr » et `Last name` sous « en »

#### Scenario: Filtre
- **WHEN** l'on tape `last` dans le filtre
- **THEN** la seule ligne montrée est celle de `Personne.nom`

#### Scenario: Tri par nom
- **WHEN** l'on clique sur l'en-tête « Libellé »
- **THEN** les libellés sont dans l'ordre alphabétique de cette colonne, et `app.json` n'est pas à enregistrer

### Requirement: Texte saisi dans la table
Un texte SHALL se saisir directement dans la cellule de sa langue, sans changer de formulaire. Appliquer SHALL le montrer dans la fenêtre principale.

#### Scenario: Libellé traduit
- **WHEN** l'on remplace `Nom` par `Nom de famille` sous « fr » dans la ligne de `Personne.nom`, puis applique
- **THEN** l'en-tête de la colonne de la table de la fenêtre principale est `Nom de famille`

#### Scenario: Texte manquant donné
- **WHEN** le libellé de `Personne.nom` n'a pas de texte anglais, que l'on tape `Surname` sous « en » et que l'on applique, puis enregistre
- **THEN** le libellé a dans `app.json` un texte de langue `en`, `Surname`, et garde son texte français

### Requirement: Libellé ajouté ou retiré
Les boutons « + Élément » et « + Texte » SHALL ajouter un libellé d'élément ou un texte, et « Supprimer » retirer la ligne sélectionnée. Un texte retiré que d'autres objets citent SHALL laisser après Appliquer une erreur sur chacun d'eux.

#### Scenario: Texte ajouté
- **WHEN** l'on ajoute un texte, lui donne la clé `essai` et le texte français `Essai`, puis applique
- **THEN** la configuration a un texte `essai`, avec le seul avertissement d'un texte que rien ne cite

#### Scenario: Libellé d'élément ajouté
- **WHEN** l'on ajoute un libellé d'élément, choisit `Annuaire.personnes` dans la liste de sa cellule « Libellé », tape `Personnes` sous « fr », puis applique
- **THEN** la configuration a ce libellé, sans problème

#### Scenario: Texte utilisé retiré
- **WHEN** l'on sélectionne la ligne `action-ajouter-personne`, clique sur « Supprimer », puis applique
- **THEN** le champ `Libellé` de l'action `ajouter-personne` a une erreur de référence non résolue

### Requirement: Langue ajoutée ou déplacée
Une langue ajoutée SHALL avoir sa colonne après Appliquer, avec des cellules vides. L'ordre des langues SHALL se changer dans leur table : la première est la langue par défaut.

#### Scenario: Espagnol ajouté
- **WHEN** l'on ajoute une langue de code `es`, puis applique
- **THEN** la table des libellés a une colonne « es » après « en », sans texte, et le menu de la langue de la fenêtre principale propose l'espagnol

#### Scenario: Langue par défaut
- **WHEN** l'on monte `en` au premier rang, applique, enregistre, puis rouvre l'annuaire sans état de session ni langue du système
- **THEN** sa langue courante est l'anglais

### Requirement: Langue retirée
Retirer une langue SHALL retirer à Appliquer tous les textes de cette langue, dans la même transaction, et sa colonne.

#### Scenario: Anglais retiré
- **WHEN** l'on retire la langue `en`, puis applique
- **THEN** la table des libellés n'a plus de colonne « en », aucun libellé n'a de texte anglais, et la configuration n'a pas de problème

#### Scenario: Retrait annulé
- **WHEN** l'on retire la langue `en`, puis annule
- **THEN** la langue et tous les textes anglais sont là

#### Scenario: Textes modifiés et langue retirée ensemble
- **WHEN** l'on change le texte français de `Personne.nom`, retire la langue `en`, puis applique une seule fois
- **THEN** le libellé a le nouveau texte français, sans texte anglais, et la révision a augmenté de un

### Requirement: Langue ou clé renommée
Renommer le code d'une langue SHALL garder ses textes, et renommer la clé d'un texte SHALL garder les objets de la configuration qui le citent.

#### Scenario: Code d'une langue
- **WHEN** l'on remplace `en` par `en-GB`, puis applique
- **THEN** la table a une colonne « en-GB », avec les textes anglais, et la configuration n'a pas de problème

#### Scenario: Clé d'un texte
- **WHEN** l'on remplace la clé `action-ajouter-personne` par `action-ajouter`, puis applique et enregistre
- **THEN** l'action `ajouter-personne` a dans `app.json` le libellé `action-ajouter`, et la configuration n'a pas de problème

### Requirement: Problème d'un libellé montré
Cliquer sur le problème d'un libellé dans la table des problèmes SHALL sélectionner le nœud « Libellés » et montrer la ligne de ce libellé.

#### Scenario: Aller à un texte inutilisé
- **WHEN** un texte `essai` que rien ne cite est la dernière ligne, et que l'on clique sur son avertissement dans la table des problèmes
- **THEN** l'arbre sélectionne `Libellés`, et le formulaire désigne la ligne `essai` comme celle à montrer
