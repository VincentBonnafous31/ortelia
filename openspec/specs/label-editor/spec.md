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
Le formulaire du nœud « Libellés » SHALL montrer les langues en table, une ligne par langue, puis tous les libellés en table, avec un filtre. La table des libellés SHALL avoir, dans l'ordre, la colonne « Libellé » (l'élément du modèle, ou la clé du texte), puis une colonne par langue, d'en-tête son code. La classe d'un libellé d'élément, qui ne sert qu'à une propriété héritée montrée autrement dans une sous-classe, SHALL se régler sous la table, dans le formulaire de la ligne sélectionnée. La table SHALL se trier par ses en-têtes.

#### Scenario: Libellés de l'annuaire
- **WHEN** l'on sélectionne `Libellés` dans l'annuaire en mode design
- **THEN** le formulaire a deux langues, `fr` et `en`, et une table de 21 libellés, de colonnes « Libellé », « fr » et « en »
- **THEN** la ligne de `Personne.nom` a `Nom` sous « fr » et `Last name` sous « en »

#### Scenario: Filtre
- **WHEN** l'on tape `last` dans le filtre
- **THEN** la seule ligne montrée est celle de `Personne.nom`

#### Scenario: Tri par nom
- **WHEN** l'on clique sur l'en-tête « Libellé »
- **THEN** les libellés sont dans l'ordre alphabétique de cette colonne, et `app.json` n'est pas à enregistrer

#### Scenario: Classe d'un libellé
- **WHEN** l'on sélectionne la ligne de `Personne.nom`, puis celle de `annuaire-titre`
- **THEN** le formulaire sous la table a le champ « Classe » pour la première, et dit que la seconde n'a pas d'autre réglage

### Requirement: Texte saisi dans la table
Un texte SHALL se saisir directement dans la cellule de sa langue, sans changer de formulaire : la table des libellés est modifiable sur place, bien qu'elle ait une fiche (voir `form-contents`). Appliquer SHALL le montrer dans la fenêtre principale.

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

### Requirement: Texte créé depuis le champ qui le choisit
Dans la fenêtre de design, chaque champ qui choisit un texte SHALL avoir un bouton de création, qui ouvre la boîte « Nouveau texte » : libellé d'une action, d'une source, d'un menu, d'un champ, d'un groupe, d'un texte fixe et d'un créateur, titre de la fenêtre, gabarit d'un libellé, texte d'une valeur décrite.

#### Scenario: Tous les champs d'un texte
- **WHEN** l'on parcourt les références non contenantes de la configuration vers un texte
- **THEN** chacune a un descripteur qui cite le créateur de textes

#### Scenario: Action créée avec son texte
- **WHEN** dans une copie de l'annuaire en mode design, on crée une action de suppression de la classe `Personne`, on crée depuis son champ `Libellé` le texte `action-retirer`, `Retirer` en français et `Remove` en anglais, on applique, puis on enregistre et rouvre
- **THEN** l'action a le libellé `Retirer` en français et `Remove` en anglais

### Requirement: Message d'une contrainte créé
Le champ `Message` d'une contrainte SHALL avoir le même bouton de création : le texte va dans les libellés de la configuration, et sa clé dans le message. Le champ reste une saisie.

#### Scenario: Message créé
- **WHEN** dans une copie de l'annuaire en mode design, on ajoute une contrainte à la classe `Personne`, que l'on crée depuis son champ `Message` le texte `contrainte-nom`, `Le nom est vide.` en français, puis que l'on applique
- **THEN** le message de la contrainte est `contrainte-nom`, les libellés ont ce texte, et le modèle et la configuration sont modifiés

#### Scenario: Message saisi
- **WHEN** l'on tape `contrainte-nom` dans le champ `Message`, puis que l'on applique
- **THEN** le message de la contrainte est `contrainte-nom`

### Requirement: Bouton de synchronisation
La table des libellés SHALL avoir au-dessus d'elle, après ses propres boutons, le bouton « Synchroniser… » (« Synchronize… » en anglais), qui ouvre la boîte de synchronisation (voir `label-sync`).

#### Scenario: Boîte ouverte
- **WHEN** l'on sélectionne « Libellés » dans l'annuaire en mode design, puis clique sur « Synchroniser… »
- **THEN** la boîte « Synchroniser les libellés » s'ouvre, et la configuration n'a pas changé

### Requirement: Texte à traduire signalé
Dans la fenêtre de design, un libellé qui n'a pas de texte, ou un texte vide, dans une ou plusieurs langues déclarées, ou dont le texte dans une autre langue que la première est encore le nom de l'élément, SHALL avoir un seul problème de sévérité information, qui cite ces langues. Il SHALL NOT figer l'aperçu ni empêcher d'enregistrer.

#### Scenario: Texte anglais absent
- **WHEN** l'on crée l'attribut `surnom` de `Personne`, dont le libellé reçoit `surnom` en français et en anglais
- **THEN** la table des problèmes a une information sur ce libellé, qui cite `en`

#### Scenario: Langue ajoutée
- **WHEN** l'on ajoute la langue `es` à l'annuaire, puis applique
- **THEN** chaque libellé a une information qui cite `es`, et la fenêtre principale propose l'espagnol

#### Scenario: Texte donné
- **WHEN** l'on tape le texte anglais du libellé de `Personne.surnom`, puis applique
- **THEN** ce libellé n'a plus de problème

#### Scenario: Nom gardé dans la première langue
- **WHEN** le libellé de `Personne.surnom` a pour texte français `surnom` et pour texte anglais `Nickname`
- **THEN** ce libellé n'a pas de problème
