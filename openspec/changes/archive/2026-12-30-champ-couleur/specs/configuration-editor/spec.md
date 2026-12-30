## ADDED Requirements

### Requirement: Champ de couleur proposé
Dans la fenêtre de design, la liste des widgets d'un champ SHALL proposer `ColorField`, « Couleur » en français, « Color » en anglais.

#### Scenario: Widget choisi
- **WHEN** dans une copie de l'annuaire en mode design, on choisit « Couleur » pour le widget d'un champ de type texte, puis que l'on applique
- **THEN** la configuration n'a pas d'erreur, et le champ déclare le widget `ColorField`

## MODIFIED Requirements

### Requirement: Table des styles
Sous « Application », l'arbre SHALL avoir un seul nœud pour les styles, « Styles », sans enfant, après « Icônes », même si l'application n'en déclare aucun. Son formulaire SHALL montrer les styles en table, une ligne par style : son nom, ses deux couleurs, chacune dans un champ de couleur, puis une case par booléen, avec les boutons pour en ajouter et en retirer. Renommer un style SHALL garder tout ce qui le cite. Un style retiré que la configuration cite encore SHALL laisser une erreur à chaque endroit qui le cite.

#### Scenario: Application neuve
- **WHEN** une application neuve entre en mode design, et que l'on sélectionne le nœud `Styles`
- **THEN** sa table est vide, avec les colonnes `Nom`, `Texte`, `Fond`, `Gras`, `Italique`, `Souligné`, `Barré` et `Chasse fixe`

#### Scenario: Style renommé
- **WHEN** le style `discret`, cité par la présentation de `Personne`, devient `efface`, que l'on applique puis enregistre
- **THEN** la règle de cette présentation cite `efface` dans `app.json`

#### Scenario: Couleur changée
- **WHEN** l'on change la couleur du fond d'un style que montre une table de la fenêtre principale, puis que l'on applique
- **THEN** cette table montre la nouvelle couleur

#### Scenario: Couleur prise dans la palette
- **WHEN** dans un test sans écran, on ouvre la palette du fond d'un style neuf, puis que l'on clique sur `rouge clair`
- **THEN** la cellule montre le code de cette couleur, et la configuration l'a après Appliquer

#### Scenario: Couleur fausse
- **WHEN** l'on tape `rouge` pour la couleur du texte d'un style, puis que l'on applique
- **THEN** cette cellule est en erreur, avec un message qui cite `rouge`
