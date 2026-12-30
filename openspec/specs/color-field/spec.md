# color-field Specification

## Purpose

Montrer et choisir une couleur gardée dans un attribut texte : une pastille et son code dans un champ, une palette, un sélecteur libre, et une pastille dans les cellules des tables.

## Requirements

### Requirement: Champ de couleur
Un `ColorField` SHALL montrer une pastille, puis le texte de la valeur, modifiable comme celui d'un `TextField`. La pastille SHALL avoir la couleur du texte si c'est un code `#` suivi de six chiffres hexadécimaux ; sinon, et sans valeur, elle SHALL être vide et barrée. Un texte qui n'est pas une couleur SHALL rester dans la copie tel qu'il est tapé.

#### Scenario: Couleur montrée
- **WHEN** un `ColorField` montre un objet dont l'attribut vaut `#B3261E`
- **THEN** son texte est `#B3261E`, et sa pastille a la couleur `#b3261e`

#### Scenario: Code incomplet
- **WHEN** on tape `#b32` dans le champ
- **THEN** la copie a `#b32`, et la pastille n'a pas de couleur

#### Scenario: Champ sans valeur
- **WHEN** l'attribut n'a pas de valeur
- **THEN** le texte est vide, et la pastille n'a pas de couleur

### Requirement: Palette
La pastille SHALL ouvrir une palette de quatre rangées : les onze couleurs de la bibliothèque d'icônes en teinte claire, les mêmes telles quelles, les mêmes en teinte foncée, puis blanc, argent, anthracite et noir. Chaque couleur SHALL avoir un nom dans la langue courante, montré en infobulle. Un texte noir SHALL avoir un contraste d'au moins 4,5 sur chaque teinte claire, et un texte blanc sur chaque teinte foncée.

#### Scenario: Rangées de la palette
- **WHEN** la langue courante est `fr`
- **THEN** les rangées ont onze, onze, onze et quatre couleurs ; la première de chacune est `bleu clair`, `bleu`, `bleu foncé` et `blanc`

#### Scenario: Contraste des teintes
- **WHEN** on calcule le contraste de chaque teinte claire avec le noir, et de chaque teinte foncée avec le blanc
- **THEN** il est toujours d'au moins 4,5

#### Scenario: Noms différents
- **WHEN** on lit les noms de la palette en français, puis en anglais
- **THEN** dans chaque langue, deux couleurs n'ont jamais le même nom

### Requirement: Couleur choisie
Un clic sur une couleur de la palette SHALL donner son code au champ, en minuscules, et fermer la palette. La couleur du champ SHALL y être montrée comme choisie, si elle en fait partie. « Aucune » SHALL retirer la valeur, et être grisé sans valeur. Fermer la palette sans choisir SHALL NOT changer la copie.

#### Scenario: Couleur de la palette
- **WHEN** on ouvre la palette d'un champ vide, puis que l'on clique sur `bleu`
- **THEN** la copie a `#2f7fd6`, et la palette est fermée

#### Scenario: Couleur retirée
- **WHEN** la palette d'un champ qui a une valeur est ouverte, et que l'on clique sur « Aucune »
- **THEN** la copie n'a plus de valeur

#### Scenario: Palette fermée sans choix
- **WHEN** la palette est ouverte, et que l'on appuie sur Échap
- **THEN** la palette est fermée, et la copie n'a pas changé

#### Scenario: Champ non modifiable
- **WHEN** le descripteur de l'attribut le rend non modifiable
- **THEN** la pastille montre la couleur, et un clic sur elle n'ouvre rien

### Requirement: Autre couleur
« Autre couleur… » SHALL déplier, dans la palette, un carré qui donne la saturation et la luminosité, et une barre qui donne la teinte. Les glisser SHALL changer la copie aussitôt, la palette restant ouverte ; comme pour un texte que l'on tape, la vérification et les champs visibles SHALL suivre quand on relâche le curseur, ou quand la palette se ferme avant. Sans couleur, la barre SHALL donner la teinte pure. La teinte choisie SHALL être gardée quand la couleur devient noire, blanche ou grise. Les textes du sélecteur SHALL suivre la langue courante.

#### Scenario: Teinte changée
- **WHEN** dans un test sans écran, le champ vaut `#ff0000`, et que l'on clique au milieu de la barre de teinte
- **THEN** la copie a `#00ffff`, et la palette reste ouverte

#### Scenario: Teinte d'un champ vide
- **WHEN** dans un test sans écran, le champ est vide, ou contient `#b32`, et que l'on clique au milieu de la barre de teinte
- **THEN** la copie a `#00ffff`

#### Scenario: Curseur glissé
- **WHEN** dans un test sans écran, on glisse le curseur de la teinte de `#ff0000` à `#00ffff`, puis que l'on relâche, ou que l'on appuie sur Échap
- **THEN** l'interface émet des textes tapés pendant le geste, et un seul champ quitté à la fin

#### Scenario: Teinte gardée dans le noir
- **WHEN** dans un test sans écran, le champ vaut `#0000ff`, que l'on clique au coin en bas à droite du carré, puis au coin en haut à droite
- **THEN** la copie a `#000000`, puis de nouveau `#0000ff`

### Requirement: Couleur dans une cellule
Une cellule d'une table en lecture seule, dans une vue ou dans un formulaire, SHALL montrer une pastille avant le texte de sa valeur si le formulaire de la classe de la ligne déclare un `ColorField` pour le même attribut, dans un groupe ou un onglet compris, et si la valeur est une couleur. Le filtre et le tri SHALL lire le texte.

#### Scenario: Vue table
- **WHEN** une vue table montre l'attribut `teinte`, que le formulaire de la classe montre par un `ColorField` dans un groupe, et qu'une ligne a `#2f9a57`
- **THEN** la cellule a la couleur `#2f9a57` et le texte `#2f9a57`, et le filtre `9a57` garde la ligne

#### Scenario: Valeur qui n'est pas une couleur
- **WHEN** la valeur de la cellule est `vert`
- **THEN** la cellule montre le texte `vert`, sans pastille

#### Scenario: Champ de texte
- **WHEN** le formulaire de la classe montre l'attribut par un `TextField`, ou que la classe n'a pas de formulaire
- **THEN** la cellule montre le texte, sans pastille

#### Scenario: Table en textes d'un formulaire
- **WHEN** la table en textes d'un formulaire montre les objets de cette classe, et que l'on change la couleur de la ligne dans la fiche
- **THEN** la cellule montre la nouvelle couleur avant Appliquer
