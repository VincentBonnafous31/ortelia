## ADDED Requirements

### Requirement: Icône d'une cellule
La cellule d'une colonne qui déclare une icône (voir `app-config`) SHALL avoir, en plus de sa valeur, une icône calculée pour l'objet de la ligne, avec les valeurs courantes du document :
- `ObjectIcon` : l'icône et les décorations que la présentation de la classe de l'objet donne dans le jeu de la vue (voir `icons`), sans marque de validation ;
- `ConditionalIcon` : l'image de son attribut `image`, sinon l'icône de sa première règle vraie, sinon son icône par défaut, sinon aucune, et ses décorations vraies, selon les règles d'une section `icon`.

Une condition SHALL pouvoir porter sur toute propriété de l'objet de la ligne, montrée ou non par la table. Une colonne qui ne déclare pas d'icône n'en a pas, et une colonne déduite du modèle non plus.

#### Scenario: Icône de l'objet
- **WHEN** dans une copie de l'annuaire, la colonne `nom` déclare `"icon": { "_type_": "ObjectIcon" }`
- **THEN** la cellule `Dupont` de cette colonne a l'icône `personne` et le texte `Dupont`, et les autres colonnes n'ont pas d'icône

#### Scenario: Première règle vraie
- **WHEN** la colonne `situation` a une règle `situation` égal à `MARIE` donne `mariage`, puis une règle `situation` renseignée donne `autre`
- **THEN** l'icône est `mariage` pour une personne mariée, `autre` pour une personne célibataire, et une personne sans situation n'en a pas

#### Scenario: Condition sur une autre propriété
- **WHEN** la colonne `nom` a une décoration de condition `contact_autorise` égal à `false`
- **THEN** les cellules des trois personnes dont `contact_autorise` vaut `false` ont cette décoration, que la table montre ou non la colonne `contact_autorise`

#### Scenario: Valeur modifiée
- **WHEN** une transaction du document change la situation d'une personne de `CELIBATAIRE` en `MARIE`
- **THEN** à la révision suivante, l'icône de sa cellule est `mariage`

#### Scenario: Classe sans icône
- **WHEN** la colonne `nom` déclare `ObjectIcon`, et que la présentation de `Personne` n'a pas de section `icon`
- **THEN** l'application s'ouvre, et les cellules de cette colonne ont leur texte, sans icône

### Requirement: Valeur masquée
Une colonne qui déclare `"hideValue": true` SHALL ne montrer dans ses cellules que leur icône : ni texte, ni case à cocher. Sa valeur SHALL être donnée à part, comme texte de la cellule, un booléen valant le texte de `vrai` ou de `faux` dans la langue courante, et une valeur absente n'ayant pas de texte. Le tri, l'en-tête et le filtre de la colonne SHALL être ceux de sa valeur, comme si elle était montrée. L'icône SHALL suivre l'alignement déclaré de la colonne (`align`), et être centrée sinon.

#### Scenario: Case à cocher remplacée
- **WHEN** la colonne `contact_autorise` masque sa valeur, avec une règle `contact_autorise` égal à `true` donne `autorise` et l'icône par défaut `interdit`
- **THEN** la cellule d'une personne qui autorise le contact a l'icône `autorise`, sans case, et le texte `vrai`

#### Scenario: Tri d'une valeur masquée
- **WHEN** la colonne `situation` masque sa valeur, et que l'on trie par elle
- **THEN** les lignes sont dans l'ordre des littéraux du modèle, comme si la valeur était montrée

#### Scenario: Filtre d'une valeur masquée
- **WHEN** la même colonne masque sa valeur, et que l'on saisit `pacsé` dans le filtre
- **THEN** seule la personne pacsée reste

### Requirement: Icônes calculées pour les lignes montrées
Les conditions d'une colonne SHALL n'être évaluées que pour les lignes demandées par l'interface, sauf celles qui comparent un objet à ses voisins (`Unique`, voir `conditions`) : leurs icônes SHALL être calculées pour toutes les lignes une seule fois par révision, les valeurs des voisins n'étant comptées qu'une fois.

#### Scenario: Défilement d'une grande table
- **WHEN** l'interface demande les lignes 120 à 160 d'une table de 50 000 personnes dont une colonne a deux règles sans `Unique`
- **THEN** les conditions ne sont évaluées que pour ces 41 lignes

#### Scenario: Nom en double
- **WHEN** la colonne `nom` de cette table a une règle dont la condition est la négation de `Unique` sur `nom`, et que la table est montrée plusieurs fois sans changement de révision
- **THEN** les cellules des personnes de même nom ont l'icône de cette règle, et les valeurs n'ont été comptées qu'une fois

### Requirement: Dessin d'une icône dans une cellule
L'interface SHALL dessiner l'icône d'une cellule comme celle d'une ligne d'arbre (voir `icons`), au bord gauche de la cellule, la valeur gardant son alignement dans la place qui reste. Cette place SHALL être la même sur toutes les lignes de la colonne, avec ou sans icône. Le texte d'une valeur masquée SHALL être l'infobulle de sa cellule et le nom de son icône pour l'accessibilité. L'interface MUST NOT calculer quelle icône montrer.

#### Scenario: Textes alignés
- **WHEN** dans un test sans écran, la colonne `situation` montre une icône pour les personnes mariées seulement
- **THEN** les textes de la colonne ont le même bord gauche, et l'icône d'une personne mariée est à gauche de son texte

#### Scenario: Nombre aligné à droite
- **WHEN** dans un test sans écran, la colonne `nombre_enfants` déclare une icône par défaut
- **THEN** les icônes ont le même bord gauche, et les nombres le même bord droit

#### Scenario: Valeur masquée nommée
- **WHEN** dans un test sans écran, la colonne `situation` masque sa valeur
- **THEN** la cellule d'une personne mariée contient une image nommée `Marié(e)`, et aucun texte

#### Scenario: Clic sur une icône
- **WHEN** dans un test sans écran, on clique sur l'icône d'une cellule
- **THEN** l'interface émet la demande de sélection de sa ligne

## MODIFIED Requirements

### Requirement: Largeur des colonnes
Chaque colonne SHALL avoir une largeur : celle de l'état de session de sa vue, s'il est restauré et l'enregistre (voir `session-state`), sinon celle de sa présentation, sinon une largeur par défaut selon son type, augmentée de la place de l'icône si la colonne montre une icône et sa valeur. Le redimensionnement d'une colonne SHALL changer la largeur de cette colonne seulement, et cette largeur SHALL la suivre quand elle change de place.

#### Scenario: Largeur qui suit sa colonne
- **WHEN** on élargit la colonne `nom` à 200 points, puis qu'on la déplace en troisième position
- **THEN** la colonne `nom` a toujours 200 points de large, et les autres colonnes gardent leur largeur

#### Scenario: Largeur par défaut avec une icône
- **WHEN** la colonne `situation` déclare une icône et pas de largeur
- **THEN** elle est plus large que sans icône, de la place de l'icône

#### Scenario: Largeur de l'état de session
- **WHEN** la présentation donne 140 points à la colonne `nom`, et que l'état de session restauré lui en donne 180
- **THEN** la colonne `nom` a 180 points de large
