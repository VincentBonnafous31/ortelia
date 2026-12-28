## MODIFIED Requirements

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
