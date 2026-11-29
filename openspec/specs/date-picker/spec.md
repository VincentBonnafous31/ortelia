# date-picker Specification

## Purpose

Choisir une date dans un calendrier propre à Ortelia, dont tous les textes suivent la langue courante : le mois affiché, le choix du mois et de l'année, les jours de la semaine, et le choix d'un jour.

## Requirements

### Requirement: Mois affiché à l'ouverture
Le calendrier d'un champ SHALL s'ouvrir sur le mois de la date de la copie ou, sans date, sur le mois du jour courant, en UTC. Un seul calendrier SHALL être ouvert à la fois : en ouvrir un ferme l'autre.

#### Scenario: Calendrier de Dupont
- **WHEN** la vue `proprietes` montre `Dupont`, né le 1985-03-12, et que l'on ouvre le calendrier du champ `date_naissance`
- **THEN** le calendrier montre mars 1985

#### Scenario: Calendrier sans date
- **WHEN** l'objet montré n'a pas de `date_naissance`, et que l'on ouvre son calendrier
- **THEN** le calendrier montre le mois du jour courant, en UTC

### Requirement: Grille du mois
Le calendrier SHALL montrer les jours du mois affiché en semaines de sept colonnes, du lundi au dimanche, chaque jour dans la colonne de son jour de la semaine, sans jour des mois voisins. Les colonnes SHALL avoir pour en-têtes les noms abrégés des jours dans la langue courante.

#### Scenario: Mars 1985
- **WHEN** le calendrier montre mars 1985, la langue courante étant `fr`
- **THEN** les en-têtes sont `lun.`, `mar.`, `mer.`, `jeu.`, `ven.`, `sam.` et `dim.`, la première semaine a ses quatre premières cases vides puis les jours 1, 2 et 3, et le mois tient en cinq semaines, la dernière finissant par le 31, un dimanche

### Requirement: Jour de la date marqué
Le jour de la date de la copie SHALL être marqué comme choisi quand le calendrier montre son mois ; aucun jour SHALL NOT l'être dans un autre mois, ou sans date.

#### Scenario: 12 mars marqué
- **WHEN** le calendrier du champ `date_naissance` de `Dupont` est ouvert sur mars 1985
- **THEN** seul le 12 est marqué comme choisi

### Requirement: Choix du mois et de l'année
Le calendrier SHALL permettre de changer de mois affiché par un bouton « mois précédent », un bouton « mois suivant », une liste des douze mois, par leur nom complet dans la langue courante, et une liste des années de 1900 à 2100, complétée par l'année affichée si elle en sort. Changer de mois SHALL NOT changer la copie.

#### Scenario: Mois suivant en fin d'année
- **WHEN** le calendrier montre décembre 1985, et que l'on clique sur le bouton « mois suivant »
- **THEN** il montre janvier 1986

#### Scenario: Année choisie dans la liste
- **WHEN** le calendrier montre mars 1985, et que l'on choisit 1990 dans la liste des années
- **THEN** il montre mars 1990, et la copie a toujours 1985-03-12 pour `date_naissance`

### Requirement: Choix d'un jour
Un clic sur un jour SHALL le donner pour valeur à la copie et fermer le calendrier.

#### Scenario: 20 mars 1990
- **WHEN** le calendrier de `date_naissance` montre mars 1990, et que l'on clique sur le 20
- **THEN** la copie a 1990-03-20 pour `date_naissance`, et le calendrier est fermé

### Requirement: Fermeture sans choix
Échap, un clic hors du calendrier ou un nouveau clic sur son bouton SHALL fermer le calendrier sans changer la copie.

#### Scenario: Échap dans le calendrier
- **WHEN** dans un test sans écran, le calendrier du champ `date_naissance` de `Dupont` est ouvert, et que l'on appuie sur Échap
- **THEN** à l'image suivante, le calendrier est fermé, et le champ affiche toujours `12 mars 1985`

### Requirement: Textes du calendrier dans la langue courante
Les noms des mois et des jours du calendrier SHALL être ceux de la langue courante, comme dans les motifs de date (`value-formats`). Le bouton qui ouvre le calendrier et les boutons « mois précédent » et « mois suivant » SHALL avoir un libellé pour l'accessibilité, dans la langue courante (voir `ui-texts`).

#### Scenario: Calendrier en anglais
- **WHEN** la langue courante est `en`, et que le calendrier montre mars 1985
- **THEN** la liste des mois montre `March`, et les en-têtes sont `Mon`, `Tue`, `Wed`, `Thu`, `Fri`, `Sat` et `Sun`

### Requirement: Affichage et interactions du calendrier
L'interface SHALL dessiner le calendrier que décrit la présentation, sous le champ, au premier plan, et traduire en intentions les clics sur ses boutons, ses listes et ses jours, et sa fermeture.

#### Scenario: Calendrier ouvert dans l'interface
- **WHEN** dans un test sans écran, la vue `proprietes` montre `Dupont`, et que l'on clique sur le bouton de libellé `Calendrier`
- **THEN** à l'image suivante, la liste des mois montre `mars`, et le jour `12` est présent

#### Scenario: Jour cliqué dans l'interface
- **WHEN** dans un test sans écran, ce calendrier est ouvert, et que l'on clique sur le jour `20`
- **THEN** à l'image suivante, le calendrier est fermé, et le champ de libellé `Né le` affiche `20 mars 1985`
