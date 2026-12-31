## MODIFIED Requirements

### Requirement: Colonnes de la section table
Un contenu en table SHALL avoir, pour une classe de lignes dont la présentation a une section table avec des colonnes, les colonnes de cette section, sauf celles qu'elle déclare `hidden` et celles d'un conteneur (`of`), dont le formulaire montre déjà l'objet, dans leur ordre, avec leur largeur et leur format, puis celles des contenus en colonnes de son formulaire. La section est celle qu'une vue table lirait : dans le jeu de présentations de la vue, celle de la classe ou de sa plus proche super-classe. Une cellule SHALL être le champ que le formulaire de la classe a pour cette propriété, à défaut un champ sans option. Deux classes SHALL partager une colonne pour la même propriété, pour des propriétés de même nom, ou pour la même clé de libellé de leurs champs. Une table avec une ligne par objet (`rowPer`) et la boîte qui crée un objet MUST NOT lire les colonnes de la section : elles gardent les champs du formulaire. L'en-tête d'une colonne partagée ne SHALL montrer une unité que si toutes les classes ont la même. L'alignement, l'icône et la valeur masquée d'une colonne SHALL valoir dans une table en textes, et être sans effet dans une table dont les cellules se modifient.

#### Scenario: Même colonnes que la vue table
- **WHEN** dans une application d'essai, la section table de `Intervention` a les colonnes `date` puis `genre`, et que le formulaire de `Station` montre ses interventions en table
- **THEN** cette table a les colonnes `date` puis `genre`, comme une vue table des interventions

#### Scenario: Propriété sans champ
- **WHEN** la section table a une colonne `cout`, que le formulaire de la classe ne montre pas
- **THEN** la table a cette colonne ; sa cellule se modifie dans une table sans fiche, et se lit seulement dans une table en textes, dont la fiche ne montre pas `cout`

#### Scenario: Section d'une super-classe
- **WHEN** seule la super-classe des classes des lignes a une section table
- **THEN** la table a une fois chacune de ses colonnes, partagée par toutes les lignes

#### Scenario: Colonne partagée par la clé de libellé
- **WHEN** l'on montre la table des libellés de l'annuaire en mode design, où les sections table de `ElementLabel` et de `TextLabel` ont `element` et `key`
- **THEN** elle a une seule colonne « Libellé », pour l'élément ou la clé, puis une colonne par langue

#### Scenario: Format d'une colonne
- **WHEN** la section table montre une date au format `MM/dd/yyyy`, le formulaire de la classe au format `dd/MM/yyyy`, et que l'on tape `03/05/2026` dans la cellule
- **THEN** la date est lue au format de la colonne : le 5 mars

#### Scenario: Largeur changée en mode design
- **WHEN** en mode design, on change la largeur d'une colonne de la section, une table de ce contenu étant montrée, puis applique
- **THEN** la colonne prend sa nouvelle largeur

#### Scenario: Section table modifiée
- **WHEN** en mode design, on ajoute une colonne à la section table de la classe, puis applique
- **THEN** la table du contenu a la colonne de plus

#### Scenario: Unités différentes
- **WHEN** deux classes d'une liste ont chacune un attribut `valeur`, l'un en `mm`, l'autre en `degC`, qui partagent une colonne
- **THEN** son en-tête n'a pas d'unité

#### Scenario: Colonne masquée
- **WHEN** la section table de `Intervention` a les colonnes `date` et `technicien`, celle-ci masquée, et que ses interventions sont montrées en table avec une fiche
- **THEN** la table n'a pas la colonne `technicien`, et la fiche de la ligne montre ce champ

#### Scenario: Colonne d'un conteneur
- **WHEN** la section table de `Intervention` a les colonnes `{ "of": "Station" }`, `date` et `technicien`, et trie par la première, et que le formulaire de `Station` montre ses interventions en table
- **THEN** cette table a les colonnes `date` et `technicien`, dans l'ordre de la liste

#### Scenario: Seulement des colonnes d'un conteneur
- **WHEN** la section table de `Intervention` n'a que la colonne `{ "of": "Station" }`
- **THEN** la table du formulaire a les champs du formulaire d'`Intervention`, comme sans section
