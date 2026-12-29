## MODIFIED Requirements

### Requirement: Options d'un contenu en table
Un contenu en table SHALL avoir les options de la section `table` qu'une vue table de la même liste lirait, dans le jeu de présentations du formulaire (voir « Options d'une table » de `table-view`), qu'il ait une ligne par objet désigné (`rowPer`) ou non. Les options `movable`, `columnFilter`, `columnChoice` et `keepSettings` et les filtres préparés SHALL y être sans effet : ses colonnes sont des champs de saisie, que l'utilisateur ne déplace, ne filtre ni ne choisit, et ses lignes celles d'une copie de travail. La boîte qui crée un objet SHALL avoir les options par défaut.

#### Scenario: Même options que la vue table
- **WHEN** dans une application d'essai, la section table de `Intervention` déclare `filter` et `counter`, et que le formulaire de `Station` montre ses interventions en table
- **THEN** cette table a un filtre et le nombre d'éléments, comme une vue table des interventions

#### Scenario: Options d'une classe abstraite
- **WHEN** la section table de la classe du type de la liste, abstraite, déclare `filter` sans colonne, et que ses sous-classes n'ont pas de section
- **THEN** la table a un filtre, et les colonnes sont les champs de leurs formulaires

#### Scenario: Table à une ligne par objet
- **WHEN** l'on montre le nœud `Présentations` de l'annuaire en mode design
- **THEN** sa table a un filtre et le nombre de classes, et les colonnes de son formulaire

#### Scenario: Colonnes d'un contenu sans choix
- **WHEN** la section table de `Intervention` a la colonne `date` et déclare `columnChoice`, et que le formulaire de `Station` montre ses interventions en table
- **THEN** cette table a la seule colonne `date`

#### Scenario: Compteur d'un contenu sans filtre
- **WHEN** la section table de `Intervention` déclare `counter`, `columnFilter` et un filtre préparé `active`, sans `filter`, et que le formulaire de `Station` montre ses trois interventions en table
- **THEN** cette table annonce `3`
