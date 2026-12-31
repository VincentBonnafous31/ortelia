# styles Specification

## Purpose

Montrer l'état d'un objet par l'aspect de sa ligne : styles nommés déclarés dans `app.json` (couleurs, gras, italique, souligné, barré, chasse fixe), choisis par des conditions pour les lignes d'une classe et pour les cellules d'une colonne, dans les tables des vues et des formulaires.

## Requirements

### Requirement: Styles de l'application
`app.json` SHALL déclarer les styles de l'application dans l'objet `styles`, obligatoire, dont la liste `items` est facultative et sans ordre. Un style SHALL avoir un nom (`name`) et des clés toutes facultatives : `color`, la couleur du texte, `backgroundColor`, celle du fond, puis les booléens `bold` (gras), `italic` (italique), `underline` (souligné), `strikethrough` (barré) et `monospace` (chasse fixe), faux par défaut. Un nom vide MUST être refusé, et deux styles MUST NOT avoir le même nom. Un style que rien ne cite SHALL donner un avertissement.

#### Scenario: Application sans style
- **WHEN** `app.json` déclare `"styles": {}`
- **THEN** la vérification réussit, et l'application n'a pas de style

#### Scenario: Styles non déclarés
- **WHEN** `app.json` n'a pas de clé `styles`
- **THEN** la lecture échoue avec une erreur qui cite `styles`

#### Scenario: Nom en double
- **WHEN** `styles` contient deux styles de nom `alerte`
- **THEN** la vérification échoue avec une erreur qui cite `alerte`, à la position `styles.items[1]`, clé `name`

#### Scenario: Nom vide
- **WHEN** un style a pour nom `""`
- **THEN** la vérification échoue avec une erreur située à la clé `name` de ce style

#### Scenario: Style inutilisé
- **WHEN** `styles` contient un style `alerte` que rien ne cite
- **THEN** l'application s'ouvre avec un avertissement qui cite `alerte`

#### Scenario: Style sans clé
- **WHEN** une règle cite le style `{ "name": "normal" }`
- **THEN** la vérification réussit

### Requirement: Couleur d'un style
Une couleur SHALL s'écrire comme en CSS par `#` suivi de six chiffres hexadécimaux, majuscules ou minuscules. Une autre écriture MUST être refusée, avec une erreur qui cite le style et le code, située à la clé de la couleur.

#### Scenario: Couleur valide
- **WHEN** un style déclare `"backgroundColor": "#FFE0e0"`
- **THEN** la vérification réussit, et son fond a pour composantes 255, 224 et 224

#### Scenario: Couleurs refusées
- **WHEN** un style déclare pour `color` l'un des codes `red`, `#fff`, `ff0000` ou `#ff00zz`
- **THEN** la vérification échoue avec une erreur qui cite ce code, clé `color`

### Requirement: Section `style` vérifiée
La présentation d'une classe SHALL pouvoir déclarer une section `style` : un style par défaut (`default`, facultatif) et des règles (`rules`, facultatives), chacune avec une condition (`when`) et un style (`style`). Chaque style cité MUST être déclaré dans `styles`, et chaque condition est vérifiée contre la classe de la présentation (voir `conditions`). Une section sans défaut ni règle MUST être refusée. Une erreur cite la classe et est située dans la section.

#### Scenario: Style selon une condition
- **WHEN** la présentation de `Personne` déclare `"style": { "rules": [ { "when": { "_type_": "Compare", "path": "contact_autorise", "op": "EQ", "value": "false" }, "style": "discret" } ] }`, et que `styles` déclare `discret`
- **THEN** la vérification réussit

#### Scenario: Style inconnu
- **WHEN** cette règle cite le style `discrete`, absent de `styles`
- **THEN** la vérification échoue avec une erreur qui cite `discrete` et `Personne`, à la position `presentations.items[2].style.rules[0]`, clé `style`

#### Scenario: Condition fausse de forme
- **WHEN** la condition de cette règle a pour chemin `contact`
- **THEN** la vérification échoue avec une erreur qui cite `contact`, à la position `presentations.items[2].style.rules[0].when`, clé `path`

#### Scenario: Section vide
- **WHEN** la présentation de `Personne` déclare `"style": {}`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`

### Requirement: Style d'une colonne vérifié
Une colonne de la section table SHALL pouvoir déclarer une section `style`, aux mêmes clés et vérifiée de la même façon. Ses conditions portent sur l'objet de la ligne, que la table montre leurs attributs ou non.

#### Scenario: Style de toute une colonne
- **WHEN** la colonne `code` de `Personne` déclare `"style": { "default": "code" }`
- **THEN** la vérification réussit

#### Scenario: Style de colonne vide
- **WHEN** la colonne `nom` de `Personne` déclare `"style": {}`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, à la position `presentations.items[2].table.columns[0].style`

### Requirement: Style choisi pour un objet
Le style que donne une section à un objet SHALL être celui de la première règle dont la condition est vraie, seul, sinon le style par défaut, sinon aucun. Il SHALL suivre les valeurs courantes du document.

#### Scenario: Première règle vraie
- **WHEN** deux règles sont vraies pour un objet, la première citant `rouge` et la seconde `gras`
- **THEN** le style de sa ligne est `rouge` seul

#### Scenario: Style par défaut
- **WHEN** aucune règle n'est vraie, et que la section a `normal` pour défaut
- **THEN** le style de sa ligne est `normal`

#### Scenario: Valeur modifiée
- **WHEN** l'on modifie l'attribut qu'une règle compare, puis que l'on applique
- **THEN** la ligne prend le style de cette règle

### Requirement: Style d'une cellule de table
Le style d'une cellule d'une vue table SHALL réunir celui de sa ligne, donné par la présentation de la classe de l'objet dans le jeu de la vue, et celui de sa colonne, donné pour cette classe. Pour la couleur du texte et pour celle du fond, celle de la colonne SHALL l'emporter si elle est déclarée ; un booléen SHALL être vrai si l'un des deux styles le déclare vrai. Dans une table de plusieurs classes, chaque ligne suit la section de sa classe. Le style MUST NOT changer ni le tri ni les filtres.

#### Scenario: Ligne et colonne
- **WHEN** la ligne a un style de couleur `#808080`, barré, et la colonne un style de couleur `#d64545`, gras
- **THEN** la cellule de cette colonne est `#d64545`, grasse et barrée, et les autres `#808080` et barrées

#### Scenario: Fond de la ligne sous le texte de la colonne
- **WHEN** la ligne a un style de fond `#ffe0e0`, et la colonne un style de couleur `#d64545`
- **THEN** la cellule a ce fond et ce texte

#### Scenario: Style hérité
- **WHEN** `Employe` hérite de `Personne`, et que seule la présentation de `Personne` a une section `style`
- **THEN** la ligne d'un employé a le style qu'elle donne

#### Scenario: Colonne partagée
- **WHEN** deux classes d'une table ont une colonne `nom`, et que seule celle de `Employe` déclare un style
- **THEN** seules les lignes des employés l'ont dans cette colonne

#### Scenario: Aucun style
- **WHEN** ni la classe ni ses colonnes ne déclarent de style
- **THEN** aucune cellule n'a de style

### Requirement: Texte lisible sur un fond
Le texte d'une cellule qui a un fond et aucune couleur de texte SHALL être noir ou blanc, celui des deux qui a le plus fort contraste avec ce fond, quel que soit le thème.

#### Scenario: Fond clair
- **WHEN** une cellule a pour fond `#ffe0e0`, sans couleur de texte
- **THEN** son texte est noir

#### Scenario: Fond foncé
- **WHEN** une cellule a pour fond `#8b0000`, sans couleur de texte
- **THEN** son texte est blanc

### Requirement: Style d'une ligne sélectionnée
Les cellules d'une ligne sélectionnée SHALL avoir les couleurs de la sélection à la place de celles de leur style. Le gras, l'italique, les traits et la chasse fixe SHALL rester.

#### Scenario: Alerte sélectionnée
- **WHEN** l'on sélectionne une ligne dont le style a un fond rouge et le gras
- **THEN** elle a le fond de la sélection, et son texte est gras

### Requirement: Styles calculés pour les lignes montrées
Les conditions des styles SHALL n'être évaluées que pour les lignes demandées par l'interface, sauf celles qui comparent un objet à ses voisins (`Unique`, voir `conditions`) : elles SHALL l'être pour toutes les lignes une seule fois par révision. Dans la table d'un formulaire, dont les valeurs changent à chaque saisie, les voisins SHALL être comptés une seule fois par modification (voir `form-contents`).

#### Scenario: Défilement d'une grande table
- **WHEN** l'interface demande les lignes 120 à 160 d'une table de 50 000 personnes dont la classe a deux règles de style sans `Unique`
- **THEN** les conditions ne sont évaluées que pour ces 41 lignes

#### Scenario: Nom en double
- **WHEN** une règle de style est la négation de `Unique` sur `nom`, et que la table est montrée plusieurs fois sans changement de révision
- **THEN** les lignes des personnes de même nom ont ce style, et les valeurs n'ont été comptées qu'une fois

### Requirement: Style d'une ligne d'un contenu en table
Les cellules d'un contenu en table (voir `form-contents`) SHALL avoir les styles de leur ligne et de leur colonne, dans le jeu de présentations du formulaire, comme celles d'une vue table. Ils SHALL être calculés avec les valeurs de la copie de travail ; un style qui dépend d'un objet désigné par une référence non contenante reste celui du document jusqu'à Appliquer. Dans une table avec une ligne par objet désigné (`rowPer`), seul le style de la ligne vaut.

#### Scenario: Même style que la vue table
- **WHEN** dans une application d'essai, la présentation d'`Intervention` donne le style `urgent` aux interventions urgentes, et que le formulaire de `Station` montre ses interventions en table
- **THEN** la ligne d'une intervention urgente a ce style

#### Scenario: Style avant Appliquer
- **WHEN** l'on coche `urgent` dans la cellule d'une autre ligne, sans appliquer
- **THEN** cette ligne prend le style, et la vue table des interventions ne change pas

#### Scenario: Style d'une colonne
- **WHEN** la colonne `cout` de la section table d'`Intervention` déclare un style par défaut `montant`
- **THEN** les cellules de cette colonne ont ce style, et pas les autres

### Requirement: Dessin d'un style
L'interface SHALL peindre le fond d'une cellule sur toute sa surface, sans intervalle entre deux cellules voisines, y compris à la place de l'icône de l'objet de la ligne, qui a le fond de la ligne. Elle SHALL dessiner le texte avec la couleur, la police, la pente et les traits du style. Le gras SHALL être sans effet sur un texte à chasse fixe. Une case à cocher et une icône gardent leur aspect. Toutes les lignes d'une table SHALL avoir la même hauteur, quels que soient leurs styles. Dans un formulaire, où une colonne prend la largeur de ses textes et une ligne la hauteur de la plus longue zone de texte, chaque texte SHALL être mesuré dans la police de son style.

#### Scenario: Cellules d'une ligne colorée
- **WHEN** dans un test sans écran, une ligne a un style à fond et une autre n'en a pas
- **THEN** le fond de la première est une bande continue, de la hauteur d'une ligne, et la seconde a le fond de la table

#### Scenario: Texte gras
- **WHEN** dans un test sans écran, une cellule a un style gras
- **THEN** son texte est écrit avec la police grasse, et sa ligne a la même hauteur que les autres

#### Scenario: Texte large dans un formulaire
- **WHEN** une table d'un formulaire a un style gras ou à chasse fixe, plus large que la police ordinaire
- **THEN** la largeur de ses colonnes et la hauteur de ses lignes laissent à ses textes la même place autour d'eux que sans style

### Requirement: Style cité par une courbe
Un seuil et une série d'une courbe SHALL pouvoir citer un style de l'application (voir `chart-view`). Un style cité par une courbe seule SHALL NOT donner l'avertissement d'un style inutilisé. Un style inconnu MUST être refusé, avec une erreur qui cite la vue et le style.

#### Scenario: Style d'un seuil seul
- **WHEN** le style `gel` n'est cité que par un seuil d'une courbe
- **THEN** l'application s'ouvre sans avertissement

#### Scenario: Style d'un seuil inconnu
- **WHEN** un seuil de la vue `courbe` cite le style `gele`, absent de `styles`
- **THEN** la vérification échoue avec une erreur qui cite `courbe` et `gele`, située à la clé `style` du seuil
