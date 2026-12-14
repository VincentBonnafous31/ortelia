# labels Specification

## Purpose

Donner aux éléments affichés d'une application (classes, attributs, littéraux d'énumérés) des libellés traduisibles, déclarés dans `app.json`, et rendre visibles les libellés manquants ou fautifs dès le lancement.

## Requirements

### Requirement: Déclaration des libellés
`app.json` SHALL déclarer ses langues dans `languages`, une liste non vide de codes de langue, et ses libellés dans `labels`, une liste optionnelle de groupes, un par langue, chacun avec sa langue (`lang`) et ses entrées (`entries`), des paires `key` / `text`.

#### Scenario: Libellés de l'annuaire
- **WHEN** on lit `examples/annuaire/app.json`
- **THEN** les langues sont `fr` puis `en`, et la clé `Personne.nom` a pour texte `Nom` en français et `Last name` en anglais

### Requirement: Forme des clés
Une clé SHALL désigner une classe (`Personne`), un attribut d'une classe (`Personne.nom`) ou un littéral d'un énuméré (`SituationFamiliale.MARIE`). Le nom de la classe ou de l'énuméré se résout par la règle des noms qualifiés (voir `qualified-names`) : `rh.Personne` et `rh.Personne.nom` désignent la classe `Personne` du package `rh` et son attribut. Une clé citée par un formulaire, comme titre de groupe, texte fixe ou libellé d'un champ, citée comme titre de la fenêtre, comme libellé d'une action ou comme libellé d'un menu, SHALL pouvoir être libre, sans rien désigner du modèle (`Personne.identite`, `annuaire.titre`, `action.ajouter-personne`, `menu.fichier`).

#### Scenario: Libellé d'un littéral
- **WHEN** le groupe `fr` contient la clé `SituationFamiliale.MARIE` de texte `Marié(e)`
- **THEN** le libellé français du littéral `MARIE` est `Marié(e)`

#### Scenario: Clé libre d'un formulaire
- **WHEN** le groupe `fr` contient la clé `Personne.identite` de texte `Identité`, citée comme titre d'un groupe du formulaire de `Personne`
- **THEN** le titre français de ce groupe est `Identité`

#### Scenario: Clé libre du titre de la fenêtre
- **WHEN** le groupe `en` contient la clé `annuaire.titre` de texte `Directory`, citée comme titre de la fenêtre
- **THEN** le titre anglais de la fenêtre est `Directory`

#### Scenario: Clé libre d'une action
- **WHEN** le groupe `en` contient la clé `action.ajouter-personne` de texte `Add a person`, citée comme libellé de l'action `ajouter-personne`
- **THEN** le libellé anglais de l'action, dans le bandeau et le menu contextuel, est `Add a person`

#### Scenario: Clé libre d'un menu
- **WHEN** le groupe `en` de l'éditeur de modèles contient la clé `menu.fichier` de texte `File`, citée comme libellé d'un menu de la barre
- **THEN** le menu a pour texte anglais `File`

#### Scenario: Clé qualifiée
- **WHEN** le modèle a les classes `annuaire.Personne` et `rh.Personne`, et que le groupe `fr` contient les clés `rh.Personne` de texte `Salarié` et `rh.Personne.nom` de texte `Nom du salarié`
- **THEN** le libellé français de la classe `Personne` du package `rh` est `Salarié`, et celui de son attribut `nom` est `Nom du salarié`

### Requirement: Langue courante
Les libellés SHALL être cherchés dans la langue courante de l'application (voir `ui-language`), et dans elle seule.

#### Scenario: Première langue
- **WHEN** `languages` vaut `["fr", "en"]`, et que l'annuaire est ouvert sans état de session
- **THEN** l'en-tête de la colonne `nom` est `Nom`

#### Scenario: Langue choisie
- **WHEN** l'annuaire est ouvert, puis que la langue courante passe à `en`
- **THEN** l'en-tête de la colonne `nom` est `Last name`

### Requirement: Libellé d'un attribut hérité
Pour un attribut affiché avec une classe, le libellé SHALL être cherché d'abord sous la clé de cette classe, puis sous celles de ses classes mères, en remontant jusqu'à la classe qui déclare l'attribut.

#### Scenario: Sous-classe qui renomme
- **WHEN** `Employe` hérite de `Personne`, que `Personne.nom` a pour texte `Nom` et `Employe.nom` pour texte `Nom d'usage`
- **THEN** la colonne `nom` d'une table d'employés a pour en-tête `Nom d'usage`, et celle d'une table de personnes `Nom`

#### Scenario: Libellé de la classe mère
- **WHEN** `Employe` hérite de `Personne`, et seul `Personne.nom` a un libellé
- **THEN** la colonne `nom` d'une table d'employés a pour en-tête ce libellé

### Requirement: Libellé manquant visible
Si aucun libellé n'est trouvé dans la langue courante, l'élément SHALL s'afficher sous la forme `#clé#`, avec la clé de la classe affichée, même si l'autre langue a un libellé.

#### Scenario: Aucun libellé
- **WHEN** aucun groupe ne contient de clé pour l'attribut `prenom`
- **THEN** l'en-tête de la colonne est `#Personne.prenom#`

#### Scenario: Libellé dans l'autre langue seulement
- **WHEN** la langue courante est `fr`, et seul le groupe `en` contient `Personne.prenom`
- **THEN** l'en-tête de la colonne est `#Personne.prenom#`

### Requirement: Avertissement des libellés manquants
Au lancement, chaque élément que la vue affichera sans libellé dans la langue courante SHALL produire un avertissement, une seule fois par clé, qui cite la clé et la langue. C'est le cas d'un en-tête de colonne, d'un littéral d'un énuméré affiché, du titre de la fenêtre, du libellé d'une action citée par une entrée de menu, du libellé d'un menu, et, dans un formulaire affiché, d'un libellé de champ, d'un titre de groupe ou d'un texte fixe. Ces avertissements SHALL être journalisés au niveau `WARN`.

#### Scenario: Deux libellés manquants
- **WHEN** l'annuaire est ouvert, et que les clés `Personne.prenom` et `SituationFamiliale.VEUF` manquent en français
- **THEN** il y a exactement deux avertissements de libellé manquant, qui citent ces deux clés et `fr`, même après plusieurs images

#### Scenario: Titre de groupe manquant
- **WHEN** l'annuaire est ouvert, et que la clé `Personne.identite` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `Personne.identite` et `fr`, et le groupe a pour titre `#Personne.identite#`

#### Scenario: Libellé manquant dans la table et le formulaire
- **WHEN** l'annuaire est ouvert, et que la clé `Personne.nom`, montrée par la table et par le formulaire, manque en français
- **THEN** il y a un seul avertissement de libellé manquant pour `Personne.nom`

#### Scenario: Titre de la fenêtre manquant
- **WHEN** l'annuaire est ouvert, et que la clé `annuaire.titre` manque en français
- **THEN** le titre de la fenêtre est `#annuaire.titre#`, avec un avertissement qui cite `annuaire.titre` et `fr`

#### Scenario: Libellé d'une action manquant
- **WHEN** l'annuaire est ouvert, et que la clé `action.supprimer-personne`, libellé d'une action proposée par la table et l'arbre, manque en français
- **THEN** il y a un seul avertissement de libellé manquant pour `action.supprimer-personne`, et le bouton du bandeau a pour texte `#action.supprimer-personne#`

#### Scenario: Libellé d'un menu manquant
- **WHEN** l'éditeur de modèles est ouvert, et que la clé `menu.fichier` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `menu.fichier` et `fr`, et le premier menu de la barre a pour texte `#menu.fichier#`

### Requirement: Clé qui ne désigne rien
Au lancement, une clé de `labels` qui ne désigne aucune classe, aucun attribut, aucune référence ni aucun littéral du modèle, qu'aucun formulaire ne cite, qui n'est pas le titre de la fenêtre, qui n'est le libellé d'aucune action, d'aucun menu ni d'aucune source, qui n'est le gabarit d'aucun libellé, qui n'est le texte d'aucune valeur décrite et qui n'est le message d'aucune contrainte du modèle, SHALL produire un avertissement qui cite la clé et la langue, sans empêcher l'ouverture.

#### Scenario: Faute de frappe
- **WHEN** le groupe `fr` contient la clé `Personne.nmo`
- **THEN** l'application s'ouvre, avec un avertissement qui cite `Personne.nmo` et `fr`

#### Scenario: Clé citée par un formulaire
- **WHEN** le groupe `fr` contient la clé `Personne.identite`, citée comme titre d'un groupe d'un formulaire
- **THEN** l'application s'ouvre sans avertissement pour `Personne.identite`

#### Scenario: Clé du titre de la fenêtre
- **WHEN** le groupe `fr` contient la clé `annuaire.titre`, citée comme titre de la fenêtre
- **THEN** l'application s'ouvre sans avertissement pour `annuaire.titre`

#### Scenario: Clé du libellé d'une action
- **WHEN** le groupe `fr` contient la clé `action.ajouter-personne`, libellé de l'action `ajouter-personne`
- **THEN** l'application s'ouvre sans avertissement pour `action.ajouter-personne`

#### Scenario: Clé d'un gabarit et clé du texte d'une valeur
- **WHEN** le groupe `fr` contient la clé `libelle.personne`, gabarit du libellé de `Personne`, et la clé `enfants.aucun`, texte d'une valeur du descripteur de `nombre_enfants`
- **THEN** l'application s'ouvre sans avertissement pour `libelle.personne` ni pour `enfants.aucun`

#### Scenario: Clé du message d'une contrainte
- **WHEN** le groupe `fr` contient la clé `contrainte.bornes`, message de la contrainte `bornes` du modèle
- **THEN** l'application s'ouvre sans avertissement pour `contrainte.bornes`

#### Scenario: Clé du libellé d'un menu
- **WHEN** le groupe `fr` de l'éditeur de modèles contient la clé `menu.nouveau`, libellé du sous-menu `Nouveau` du menu contextuel de l'arbre
- **THEN** l'application s'ouvre sans avertissement pour `menu.nouveau`

#### Scenario: Clé citée par une source
- **WHEN** le groupe `fr` de l'éditeur de modèles contient la clé `source.modele`, libellé de la source `modele`
- **THEN** cette clé ne produit aucun avertissement

#### Scenario: Clé d'un champ de contenu
- **WHEN** le groupe `fr` de l'éditeur de modèles contient la clé `Constraint.condition`, libellé du champ de contenu `Condition` du formulaire d'une contrainte
- **THEN** cette clé ne produit aucun avertissement

### Requirement: Clé en double
Une clé présente deux fois dans le groupe d'une même langue MUST empêcher l'ouverture, avec une erreur qui cite la clé et la langue.

#### Scenario: Doublon
- **WHEN** le groupe `fr` contient deux fois la clé `Personne.nom`
- **THEN** l'ouverture échoue avec une erreur qui cite `Personne.nom` et `fr`

### Requirement: Langue non déclarée
Un groupe de libellés dont la langue n'est pas dans `languages`, ou deux groupes de la même langue, MUST empêcher l'ouverture, avec une erreur qui cite la langue.

#### Scenario: Langue absente de la liste
- **WHEN** `languages` vaut `["fr", "en"]` et qu'un groupe a pour langue `de`
- **THEN** l'ouverture échoue avec une erreur qui cite `de`

#### Scenario: Deux groupes pour une langue
- **WHEN** deux groupes ont pour langue `fr`
- **THEN** l'ouverture échoue avec une erreur qui cite `fr`

### Requirement: Libellés manquants recalculés au changement de langue
À chaque changement de langue, les avertissements de libellé manquant SHALL être ceux de la nouvelle langue, selon les règles de l'avertissement des libellés manquants, et SHALL remplacer ceux de la langue précédente. Chaque libellé manquant de la nouvelle langue SHALL être journalisé au niveau `WARN`, une fois par clé et par changement.

#### Scenario: Libellés manquants dans la nouvelle langue
- **WHEN** l'annuaire, sans libellé manquant en français, et dont la clé `Personne.prenom` manque en anglais, est ouvert en français, puis passe à `en`
- **THEN** il y a exactement un avertissement de libellé manquant, qui cite `Personne.prenom` et `en`, et la barre d'état indique `⚠ 1 warning`

#### Scenario: Retour à une langue complète
- **WHEN** l'annuaire de l'exemple précédent repasse de `en` à `fr`
- **THEN** il n'y a plus d'avertissement de libellé manquant, et la barre d'état n'est plus affichée

### Requirement: Libellés manquants d'un arbre
Au lancement, pour chaque arbre affiché, le libellé de chaque classe concrète dont l'arbre peut montrer des objets, et le libellé de chaque littéral de l'énuméré d'un attribut de libellé de ces classes, SHALL produire un avertissement de libellé manquant s'il manque dans la langue courante, avec les mêmes règles que les autres libellés manquants : une fois par clé, journalisé au niveau `WARN`, et recalculé au changement de langue.

#### Scenario: Libellé de classe manquant
- **WHEN** l'annuaire est ouvert, et que la clé `Annuaire` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `Annuaire` et `fr`, et le nœud de l'annuaire a pour libellé `#Annuaire#`

#### Scenario: Classe que l'arbre ne montre pas
- **WHEN** une vue arbre part de `/annuaire`, qu'aucune autre vue ne montre la racine, et que la clé `Racine` manque en français
- **THEN** il n'y a pas d'avertissement de libellé manquant pour `Racine`

#### Scenario: Littéral d'un attribut de libellé
- **WHEN** la présentation de `Personne` déclare le libellé `situation`, qu'aucune table ni aucun formulaire ne montre la situation, que l'annuaire a une vue arbre, et que la clé `SituationFamiliale.VEUF` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `SituationFamiliale.VEUF` et `fr`

### Requirement: Clés libres des gabarits et des valeurs
Une clé citée comme gabarit du libellé d'une présentation, ou comme texte d'une valeur d'un descripteur, SHALL pouvoir être libre, sans rien désigner du modèle (`libelle.package`, `borne.illimitee`).

#### Scenario: Clé libre d'un gabarit
- **WHEN** le groupe `fr` contient la clé `libelle.personne` de texte `{prenom} {nom}`, citée comme gabarit du libellé de `Personne`
- **THEN** le libellé français de `Dupont` est `Marie Dupont`

#### Scenario: Clé libre du texte d'une valeur
- **WHEN** le groupe `fr` contient la clé `enfants.aucun` de texte `Aucun`, citée comme texte de la valeur `0` du descripteur de `nombre_enfants`
- **THEN** la cellule `nombre_enfants` de `Martin`, qui a 0 enfant, affiche `Aucun`

### Requirement: Texte manquant d'une valeur décrite
Au lancement, le texte d'une valeur décrite d'un attribut que montre une colonne ou un champ affiché SHALL produire un avertissement de libellé manquant s'il manque dans la langue courante, avec les mêmes règles que les autres libellés manquants : une fois par clé, journalisé au niveau `WARN`, recalculé au changement de langue, et montré `#clé#`.

#### Scenario: Texte d'une valeur manquant
- **WHEN** l'annuaire est ouvert, que le descripteur de `nombre_enfants`, montré par la table et le formulaire, cite la valeur `0` par la clé `enfants.aucun`, et que cette clé manque en français
- **THEN** il y a un seul avertissement de libellé manquant pour `enfants.aucun`, et la cellule `nombre_enfants` de `Martin` affiche `#enfants.aucun#`

### Requirement: Libellés manquants des gabarits d'un arbre
Au lancement, pour chaque arbre affiché, la clé du gabarit du libellé de chaque classe dont l'arbre peut montrer des objets, le libellé de chaque littéral d'un attribut énuméré cité par ce gabarit, et le texte de chaque valeur décrite d'un attribut cité par un libellé de ces classes, SHALL produire un avertissement de libellé manquant s'il manque dans la langue courante, avec les mêmes règles que les autres libellés manquants.

#### Scenario: Gabarit manquant
- **WHEN** le libellé de `Personne` est le gabarit `libelle.personne`, que l'annuaire a une vue arbre, et que la clé `libelle.personne` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `libelle.personne` et `fr`

#### Scenario: Littéral d'un attribut de gabarit
- **WHEN** le libellé de `Personne` est un gabarit qui cite `situation`, qu'aucune table ni aucun formulaire ne montre la situation, que l'annuaire a une vue arbre, et que la clé `SituationFamiliale.VEUF` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `SituationFamiliale.VEUF` et `fr`

#### Scenario: Texte d'une valeur d'un libellé
- **WHEN** le libellé de `Personne` est `nombre_enfants`, décrit avec la valeur `0` par la clé `enfants.aucun`, qu'aucune table ni aucun formulaire ne montre `nombre_enfants`, que l'annuaire a une vue arbre, et que la clé `enfants.aucun` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `enfants.aucun` et `fr`

### Requirement: Clé libre du message d'une contrainte
Une clé citée comme message d'une contrainte d'un fichier de modèle SHALL pouvoir être libre, sans rien désigner du modèle (`contrainte.bornes`).

#### Scenario: Message en anglais
- **WHEN** le groupe `en` de `examples/model-editor/app.json` contient la clé `contrainte.bornes` de texte `The lower bound exceeds the upper bound.`, citée comme message de la contrainte `bornes` du métamodèle
- **THEN** le message anglais d'un problème `bornes` est `The lower bound exceeds the upper bound.`

### Requirement: Libellé manquant du message d'une contrainte
Au lancement, le message de chaque contrainte du modèle SHALL produire un avertissement de libellé manquant s'il manque dans la langue courante, qu'un objet viole la contrainte ou non, avec les mêmes règles que les autres libellés manquants : une fois par clé, journalisé au niveau `WARN`, recalculé au changement de langue, et montré `#clé#`.

#### Scenario: Message d'une contrainte manquant
- **WHEN** l'éditeur de modèles est ouvert, et que la clé `contrainte.bornes`, message de la contrainte `bornes` du métamodèle, manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `contrainte.bornes` et `fr`, et le message d'un problème `bornes` est `#contrainte.bornes#`

### Requirement: Libellé manquant d'une source
Le libellé d'une source absent de la langue courante SHALL produire l'avertissement de libellé manquant, et la source SHALL être nommée par `#clé#` dans les boîtes.

#### Scenario: Libellé de la source manquant
- **WHEN** l'éditeur de modèles, dont la clé `source.modele` manque en français, est modifié, puis qu'on choisit Nouveau modèle
- **THEN** il y a un avertissement de libellé manquant qui cite `source.modele` et `fr`, et la boîte nomme la source `#source.modele#`

### Requirement: Clé ambiguë
Au lancement, une clé de `labels` dont le nom de classe ou d'énuméré est ambigu SHALL produire un avertissement qui cite la clé, la langue et les noms complets qui conviennent, sans empêcher l'ouverture. Une clé ambiguë ne donne de libellé à aucun objet.

#### Scenario: Clé d'une classe homonyme
- **WHEN** le modèle a les classes `annuaire.Personne` et `rh.Personne`, et que le groupe `fr` contient la clé `Personne.nom`
- **THEN** l'application s'ouvre, avec un avertissement qui cite `Personne.nom`, `fr`, `annuaire.Personne` et `rh.Personne`
