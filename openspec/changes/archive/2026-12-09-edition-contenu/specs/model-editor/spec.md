## MODIFIED Requirements

### Requirement: Formulaire de l'objet sélectionné
L'arbre SHALL envoyer sa sélection sur le canal `selection`, que le formulaire reçoit : le formulaire SHALL montrer l'objet sélectionné seul, dans le formulaire de sa classe réelle : celui que déclare la présentation de sa classe (type de donnée, contrainte), sinon le formulaire déduit de sa classe. Les champs des références non contenantes (super-classe, type, type de base) sont des listes des cibles possibles (voir `form-editing`).

#### Scenario: Classe sélectionnée
- **WHEN** on clique sur le nœud `Classe : Personne`
- **THEN** le formulaire montre les champs `Nom`, `Abstraite` et `Super-classe`, le champ `Nom` vaut `Personne`, et la liste `Super-classe`, active, est vide

#### Scenario: Référence sélectionnée
- **WHEN** on clique sur le nœud `Référence personnes : Personne`
- **THEN** le formulaire montre les champs de `Feature` puis ceux de `Reference` : `Nom` vaut `personnes`, `Borne supérieure` vaut `*`, la liste `Type`, active, montre `Classe : Personne`, et la case `Ordonnée`, sans valeur dans le fichier, est indéterminée

### Requirement: Contraintes et conditions dans l'éditeur
Dans l'arbre de l'éditeur, une contrainte SHALL n'avoir aucun enfant. La présentation de `Constraint` SHALL déclarer son formulaire : `Nom`, `Sévérité` et `Message`, puis `Condition`, qui montre la condition en lignes (voir `form-contents`), où elle se crée, se modifie et se retire. Chaque classe de condition SHALL garder son libellé de classe, nom de la classe dans les lignes, et le libellé par genre de ses objets, que montrent les boîtes.

#### Scenario: Contrainte du métamodèle
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, et qu'on déplie la classe `Class`
- **THEN** la ligne `Contrainte : cycleHeritage` n'a pas de triangle, et l'arbre ne montre aucune condition

#### Scenario: Formulaire d'une contrainte
- **WHEN** dans cette copie, on sélectionne la contrainte `bornes` de `Feature`
- **THEN** le formulaire montre, dans l'ordre, `Nom` de valeur `bornes`, `Sévérité` sans valeur, `Message` de valeur `contrainte.bornes`, puis `Condition`, dont la première ligne est `Ou`, et aucun champ `Propriété`

#### Scenario: Libellés d'une comparaison
- **WHEN** dans cette copie, on prépare le libellé des conditions de `bornes` et de `cycleHeritage` (voir `object-labels`)
- **THEN** la condition de `bornes` a le libellé `Ou`, ses deuxième et troisième conditions `Comparer : upperBound = -1` et `Comparer : lowerBound ≤ upperBound`, et celle de `cycleHeritage` `Non`, qui contient `Cycle : superClass`

#### Scenario: Libellés en anglais
- **WHEN** la langue courante passe à `en`
- **THEN** les mêmes conditions ont les libellés `Or`, `Compare: upperBound = -1`, `Not` et `Cycle: superClass`

#### Scenario: Sévérité modifiée
- **WHEN** on sélectionne la contrainte `cycleHeritage`, change sa sévérité en `WARNING` et applique
- **THEN** la contrainte a la sévérité `WARNING` dans le document

### Requirement: Valeurs par défaut de l'éditeur de modèles
Dans l'éditeur de modèles, un objet créé par une action SHALL recevoir les valeurs par défaut que le métamodèle déclare : `abstract` à faux pour une classe, `lowerBound` 0 et `upperBound` 1 pour un attribut ou une référence, `identifier` à faux pour un attribut, `containment` et `ordered` à vrai pour une référence, la sévérité `ERROR` pour une contrainte.

#### Scenario: Attribut créé dans l'éditeur
- **WHEN** dans l'éditeur de modèles, on déclenche l'action `nouvel-attribut` sur la classe `Personne`
- **THEN** le nouvel attribut a `lowerBound` 0, `upperBound` 1 et `identifier` à faux, sans nom ni type

#### Scenario: Contrainte créée dans l'éditeur
- **WHEN** dans l'éditeur de modèles, on déclenche l'action `nouvelle-contrainte` sur la classe `Personne`
- **THEN** la nouvelle contrainte a la sévérité `ERROR`, et le formulaire la montre avec la sévérité `ERROR` choisie

#### Scenario: Valeurs écrites dans le fichier du modèle
- **WHEN** dans une copie de l'éditeur de modèles, une référence est créée dans `Personne`, puis le modèle est enregistré
- **THEN** le fichier du modèle contient, pour la nouvelle référence, `"lowerBound": 0`, `"upperBound": 1`, `"containment": true` et `"ordered": true`

#### Scenario: Référence créée ordonnée
- **WHEN** dans l'éditeur de modèles, on déclenche l'action `nouvelle-reference` sur la classe `Personne`
- **THEN** la nouvelle référence a `ordered` à vrai, et le formulaire la montre avec la case `Ordonnée` cochée

### Requirement: Modèle construit de zéro
Dans l'éditeur, un modèle commencé par Nouveau modèle, complété par les actions de création et le formulaire, puis enregistré par Enregistrer sous…, SHALL donner un fichier de modèle que l'application qui le cite lit tel quel.

#### Scenario: Modèle de l'annuaire réenregistré
- **WHEN** dans une copie de `examples`, l'éditeur ouvre par Ouvrir un modèle… `annuaire/annuaire.model.json`, puis l'enregistre par Enregistrer sous… dans `annuaire/copie.model.json`, et que l'annuaire de la copie cite ce fichier au lieu de `annuaire.model.json`
- **THEN** l'annuaire s'ouvre sans erreur, avec ses dix personnes

#### Scenario: Modèle neuf enregistré
- **WHEN** dans l'éditeur, on choisit Nouveau modèle, crée un package `essai` puis une classe `Chose` concrète, nomme les deux, puis Enregistrer sous… dans un dossier temporaire
- **THEN** le fichier écrit se compile comme modèle, avec le format `0.6`, le package `essai` et la classe `Chose`

## ADDED Requirements

### Requirement: Contrainte construite dans l'éditeur
Une contrainte entière, condition comprise, SHALL pouvoir se construire dans l'éditeur, par l'action de création d'une contrainte et le formulaire de la contrainte seuls, puis s'enregistrer dans un fichier de modèle qui se compile avec elle.

#### Scenario: Copie de `bornes`
- **WHEN** dans une copie de `examples` dont la source `modele` lit `metamodel.model.json`, on crée une contrainte dans la classe `Feature`, puis, dans son formulaire, on saisit le nom `bornesCopie`, construit en lignes la condition de `bornes` (un `Ou` d'un `Non` d'une `Valeur renseignée`, d'une `Comparaison`, d'une `Comparaison d'attributs` et d'un `Et` qui contient un `Non` et une `Comparaison`, avec les chemins, opérateurs et valeurs de `bornes`), applique, puis enregistre
- **THEN** la validation du document ne donne aucun problème pour la nouvelle contrainte ni pour ses conditions, et le fichier écrit se compile comme modèle, où la contrainte `bornesCopie` de `Feature` a la même condition que `bornes`
