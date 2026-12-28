# labels Specification

## Purpose

Donner aux éléments affichés d'une application (classes, attributs, littéraux d'énumérés) des libellés traduisibles, déclarés dans `app.json`, et rendre visibles les libellés manquants ou fautifs dès le lancement.

## Requirements

### Requirement: Déclaration des libellés
`app.json` SHALL déclarer ses langues et ses libellés dans l'objet `labels` : les langues dans `languages`, une liste non vide d'objets de clé `code`, un code de langue, et les libellés dans `items`, une liste optionnelle d'objets polymorphes dont `_type_` vaut `ElementLabel` (le libellé d'un élément du modèle) ou `TextLabel` (un texte désigné par une clé). Chaque libellé SHALL avoir ses textes dans `texts`, une liste de paires `lang` / `text`, une par langue au plus.

#### Scenario: Libellés de l'annuaire
- **WHEN** on lit `test-data/annuaire/app.json`
- **THEN** les langues sont `fr` puis `en`, et le libellé de l'élément `Personne.nom` a pour texte `Nom` en français et `Last name` en anglais

#### Scenario: Genre inconnu
- **WHEN** un libellé déclare `"_type_": "Label"`
- **THEN** la lecture échoue avec une erreur qui cite `Label`

#### Scenario: Ancienne forme
- **WHEN** `labels` est une liste de libellés, comme au format 0.30, et que `formatVersion` vaut `0.32`
- **THEN** la lecture échoue avec une erreur qui donne la ligne de `labels`

### Requirement: Langue courante
Les libellés SHALL être cherchés dans la langue courante de l'application (voir `ui-language`), et dans elle seule.

#### Scenario: Première langue
- **WHEN** l'application déclare les langues `fr` puis `en`, et que l'annuaire est ouvert sans état de session
- **THEN** l'en-tête de la colonne `nom` est `Nom`

#### Scenario: Langue choisie
- **WHEN** l'annuaire est ouvert, puis que la langue courante passe à `en`
- **THEN** l'en-tête de la colonne `nom` est `Last name`

### Requirement: Libellé d'un attribut hérité
Pour un attribut affiché avec une classe, le libellé SHALL être cherché d'abord parmi ceux qui nomment l'attribut pour cette classe (clé `class` d'un `ElementLabel`), puis pour ses classes mères, en remontant jusqu'à la classe qui déclare l'attribut, dont le libellé est celui de l'élément sans `class`. Une référence SHALL suivre la même règle.

#### Scenario: Sous-classe qui renomme
- **WHEN** `Employe` hérite de `Personne`, que le libellé de l'élément `Personne.nom` a pour texte `Nom`, et qu'un second libellé du même élément, de `class` `Employe`, a pour texte `Nom d'usage`
- **THEN** la colonne `nom` d'une table d'employés a pour en-tête `Nom d'usage`, et celle d'une table de personnes `Nom`

#### Scenario: Libellé de la classe mère
- **WHEN** `Employe` hérite de `Personne`, et l'élément `Personne.nom` n'a qu'un libellé, sans `class`
- **THEN** la colonne `nom` d'une table d'employés a pour en-tête ce libellé

### Requirement: Libellé manquant visible
Si aucun libellé n'est trouvé dans la langue courante, l'élément SHALL s'afficher sous la forme `#clé#`, où la clé est celle du texte, ou le nom de l'élément avec la classe affichée (`Personne.prenom`), même si l'autre langue a un libellé.

#### Scenario: Aucun libellé
- **WHEN** aucun libellé ne désigne l'attribut `prenom` de `Personne`
- **THEN** l'en-tête de la colonne est `#Personne.prenom#`

#### Scenario: Libellé dans l'autre langue seulement
- **WHEN** la langue courante est `fr`, et le libellé de `Personne.prenom` n'a qu'un texte anglais
- **THEN** l'en-tête de la colonne est `#Personne.prenom#`

### Requirement: Avertissement des libellés manquants
Au lancement, chaque élément que la vue affichera sans libellé dans la langue courante SHALL produire un avertissement, une seule fois par clé, qui cite la clé et la langue. C'est le cas d'un en-tête de colonne, d'un littéral d'un énuméré affiché, du titre de la fenêtre, du libellé d'une action citée par une entrée de menu, du libellé d'un menu, et, dans un formulaire affiché, d'un libellé de champ, d'un titre de groupe ou d'un texte fixe. Ces avertissements SHALL être journalisés au niveau `WARN`.

#### Scenario: Deux libellés manquants
- **WHEN** l'annuaire est ouvert, et que les clés `Personne.prenom` et `SituationFamiliale.VEUF` manquent en français
- **THEN** il y a exactement deux avertissements de libellé manquant, qui citent ces deux clés et `fr`, même après plusieurs images

#### Scenario: Titre de groupe manquant
- **WHEN** l'annuaire est ouvert, et que la clé `personne-identite` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `personne-identite` et `fr`, et le groupe a pour titre `#personne-identite#`

#### Scenario: Libellé manquant dans la table et le formulaire
- **WHEN** l'annuaire est ouvert, et que la clé `Personne.nom`, montrée par la table et par le formulaire, manque en français
- **THEN** il y a un seul avertissement de libellé manquant pour `Personne.nom`

#### Scenario: Titre de la fenêtre manquant
- **WHEN** l'annuaire est ouvert, et que la clé `annuaire-titre` manque en français
- **THEN** le titre de la fenêtre est `#annuaire-titre#`, avec un avertissement qui cite `annuaire-titre` et `fr`

#### Scenario: Libellé d'une action manquant
- **WHEN** l'annuaire est ouvert, et que la clé `action-supprimer-personne`, libellé d'une action proposée par la table et l'arbre, manque en français
- **THEN** il y a un seul avertissement de libellé manquant pour `action-supprimer-personne`, et le bouton du bandeau a pour texte `#action-supprimer-personne#`

#### Scenario: Libellé d'un menu manquant
- **WHEN** l'éditeur de modèles est ouvert, et que la clé `menu-fichier` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `menu-fichier` et `fr`, et le premier menu de la barre a pour texte `#menu-fichier#`

### Requirement: Libellé en double
Un `ElementLabel` du même élément et de la même `class` qu'un libellé précédent SHALL être ignoré, avec un avertissement qui cite l'élément : le premier libellé est gardé. Deux `TextLabel` de même clé MUST empêcher l'ouverture, avec une erreur qui cite la clé. Deux textes de la même langue dans un libellé MUST empêcher l'ouverture, avec une erreur qui cite l'élément ou la clé, et la langue.

#### Scenario: Doublon
- **WHEN** deux libellés désignent l'élément `Personne.nom`, sans `class`
- **THEN** l'application s'ouvre avec un avertissement qui cite `Personne.nom`, et l'attribut a les textes du premier libellé

#### Scenario: Même élément sous deux noms
- **WHEN** un libellé désigne l'élément `Personne.nom`, et un autre `annuaire.Personne.nom`, le même attribut
- **THEN** l'application s'ouvre avec un avertissement qui cite `annuaire.Personne.nom`, et l'attribut a les textes du premier libellé

#### Scenario: Doublon né d'un changement du modèle
- **WHEN** un libellé désigne `rh.Personne` et un autre `Personne`, ambigu avec `annuaire.Personne`, puis que la classe `annuaire.Personne` est supprimée
- **THEN** l'application s'ouvre, `rh.Personne` garde le texte du premier libellé, et un avertissement cite `Personne`

#### Scenario: Deux textes de même clé
- **WHEN** deux `TextLabel` ont la clé `annuaire-titre`
- **THEN** l'ouverture échoue avec une erreur qui cite `annuaire-titre`

#### Scenario: Langue répétée dans un libellé
- **WHEN** le libellé de `Personne.nom` a deux textes de langue `fr`
- **THEN** l'ouverture échoue avec une erreur qui cite `Personne.nom` et `fr`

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
Le gabarit du libellé d'une présentation et le texte d'une valeur d'un descripteur SHALL être désignés par la clé d'un texte (`libelle-package`, `borne-illimitee`).

#### Scenario: Clé libre d'un gabarit
- **WHEN** le texte français de clé `libelle-personne` est `{prenom} {nom}`, cité comme gabarit du libellé de `Personne`
- **THEN** le libellé français de `Dupont` est `Marie Dupont`

#### Scenario: Clé libre du texte d'une valeur
- **WHEN** le texte français de clé `enfants-aucun` est `Aucun`, cité comme texte de la valeur `0` du descripteur de `nombre_enfants`
- **THEN** la cellule `nombre_enfants` de `Martin`, qui a 0 enfant, affiche `Aucun`

### Requirement: Texte manquant d'une valeur décrite
Au lancement, le texte d'une valeur décrite d'un attribut que montre une colonne ou un champ affiché SHALL produire un avertissement de libellé manquant s'il manque dans la langue courante, avec les mêmes règles que les autres libellés manquants : une fois par clé, journalisé au niveau `WARN`, recalculé au changement de langue, et montré `#clé#`.

#### Scenario: Texte d'une valeur manquant
- **WHEN** l'annuaire est ouvert, que le descripteur de `nombre_enfants`, montré par la table et le formulaire, cite la valeur `0` par la clé `enfants-aucun`, et que cette clé manque en français
- **THEN** il y a un seul avertissement de libellé manquant pour `enfants-aucun`, et la cellule `nombre_enfants` de `Martin` affiche `#enfants-aucun#`

### Requirement: Libellés manquants des gabarits d'un arbre
Au lancement, pour chaque arbre affiché, la clé du gabarit du libellé de chaque classe dont l'arbre peut montrer des objets, le libellé de chaque littéral d'un attribut énuméré cité par ce gabarit, et le texte de chaque valeur décrite d'un attribut cité par un libellé de ces classes, SHALL produire un avertissement de libellé manquant s'il manque dans la langue courante, avec les mêmes règles que les autres libellés manquants.

#### Scenario: Gabarit manquant
- **WHEN** le libellé de `Personne` est le gabarit `libelle-personne`, que l'annuaire a une vue arbre, et que la clé `libelle-personne` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `libelle-personne` et `fr`

#### Scenario: Littéral d'un attribut de gabarit
- **WHEN** le libellé de `Personne` est un gabarit qui cite `situation`, qu'aucune table ni aucun formulaire ne montre la situation, que l'annuaire a une vue arbre, et que la clé `SituationFamiliale.VEUF` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `SituationFamiliale.VEUF` et `fr`

#### Scenario: Texte d'une valeur d'un libellé
- **WHEN** le libellé de `Personne` est `nombre_enfants`, décrit avec la valeur `0` par la clé `enfants-aucun`, qu'aucune table ni aucun formulaire ne montre `nombre_enfants`, que l'annuaire a une vue arbre, et que la clé `enfants-aucun` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `enfants-aucun` et `fr`

### Requirement: Clé libre du message d'une contrainte
Le message d'une contrainte d'un fichier de modèle SHALL être désigné par la clé d'un texte de `app.json` (`contrainte-bornes`).

#### Scenario: Message en anglais
- **WHEN** dans `ortelia:design/app.json`, le texte anglais de clé `contrainte-bornes` est `The lower bound exceeds the upper bound.`, cité comme message de la contrainte `bornes` du métamodèle
- **THEN** le message anglais d'un problème `bornes` est `The lower bound exceeds the upper bound.`

### Requirement: Libellé manquant du message d'une contrainte
Au lancement, le message de chaque contrainte du modèle SHALL produire un avertissement de libellé manquant s'il manque dans la langue courante, qu'un objet viole la contrainte ou non, avec les mêmes règles que les autres libellés manquants : une fois par clé, journalisé au niveau `WARN`, recalculé au changement de langue, et montré `#clé#`.

#### Scenario: Message d'une contrainte manquant
- **WHEN** l'éditeur de modèles est ouvert, et que la clé `contrainte-bornes`, message de la contrainte `bornes` du métamodèle, manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `contrainte-bornes` et `fr`, et le message d'un problème `bornes` est `#contrainte-bornes#`

### Requirement: Libellé manquant d'une source
Le libellé d'une source absent de la langue courante SHALL produire l'avertissement de libellé manquant, et la source SHALL être nommée par `#clé#` dans les boîtes.

#### Scenario: Libellé de la source manquant
- **WHEN** l'éditeur d'essai, dont la clé `source-modele` manque en français, est modifié, puis qu'on choisit Nouveau modèle
- **THEN** il y a un avertissement de libellé manquant qui cite `source-modele` et `fr`, et la boîte nomme la source `#source-modele#`

### Requirement: Langue d'un texte non déclarée
Un texte dont la langue n'est pas dans `languages` MUST empêcher l'ouverture, avec une seule erreur par langue, qui cite cette langue et le premier libellé qui l'utilise.

#### Scenario: Langue absente de la liste
- **WHEN** l'application déclare les langues `fr` et `en`, et que le libellé de `Personne.nom` a un texte de langue `de`
- **THEN** l'ouverture échoue avec une erreur qui cite `Personne.nom` et `de`

#### Scenario: Même langue dans plusieurs libellés
- **WHEN** dans une copie de l'annuaire, dont chaque libellé a un texte anglais, `languages` ne déclare plus `en`
- **THEN** l'ouverture échoue avec une seule erreur de langue, qui cite `en`

### Requirement: Libellé d'un élément du modèle
L'`element` d'un `ElementLabel` SHALL désigner une classe (`Personne`), un attribut ou une référence (`Personne.nom`), ou un littéral d'un énuméré (`SituationFamiliale.MARIE`), par la règle des noms qualifiés (voir `qualified-names`) appliquée à ces éléments. Sa clé facultative `class` SHALL désigner la sous-classe pour laquelle vaut le libellé d'une propriété héritée.

#### Scenario: Libellé d'un littéral
- **WHEN** le libellé de l'élément `SituationFamiliale.MARIE` a pour texte français `Marié(e)`
- **THEN** le libellé français du littéral `MARIE` est `Marié(e)`

#### Scenario: Nom qualifié
- **WHEN** le modèle a les classes `annuaire.Personne` et `rh.Personne`, et que les éléments `rh.Personne` et `rh.Personne.nom` ont pour textes français `Salarié` et `Nom du salarié`
- **THEN** le libellé français de la classe `Personne` du package `rh` est `Salarié`, et celui de son attribut `nom` est `Nom du salarié`

#### Scenario: Libellé d'une référence
- **WHEN** l'application de design est ouverte en français
- **THEN** le libellé du champ `superClass` d'une classe est celui de l'élément `Class.superClass`, et celui du champ de contenu `condition` d'une contrainte celui de `Constraint.condition`

### Requirement: Texte désigné par une clé
La `key` d'un `TextLabel` SHALL désigner son texte partout où `app.json` ou un modèle cite un texte : titre de la fenêtre, libellé d'une action, d'un menu, d'une source, d'un champ ou d'un créateur, titre d'un groupe ou d'un onglet, texte fixe, gabarit d'un libellé, texte d'une valeur décrite, message d'une contrainte. Une clé citée SHALL NOT désigner un élément du modèle.

#### Scenario: Titre d'un groupe de formulaire
- **WHEN** le texte français de clé `personne-identite` est `Identité`, cité comme titre d'un groupe du formulaire de `Personne`
- **THEN** le titre français de ce groupe est `Identité`

#### Scenario: Titre de la fenêtre
- **WHEN** le texte anglais de clé `annuaire-titre` est `Directory`, cité comme titre de la fenêtre
- **THEN** le titre anglais de la fenêtre est `Directory`

#### Scenario: Libellé d'une action
- **WHEN** le texte anglais de clé `action-ajouter-personne` est `Add a person`, cité comme libellé de l'action `ajouter-personne`
- **THEN** le libellé anglais de l'action, dans le bandeau et le menu contextuel, est `Add a person`

#### Scenario: Libellé d'un menu
- **WHEN** dans l'application de design, le texte anglais de clé `menu-fichier` est `File`, cité comme libellé d'un menu de la barre
- **THEN** le menu a pour texte anglais `File`

#### Scenario: Élément cité comme un texte
- **WHEN** un groupe de formulaire a pour titre la clé `Personne`, qu'aucun `TextLabel` ne porte, alors que la classe `Personne` a un libellé
- **THEN** le groupe a pour titre `#Personne#`, avec un avertissement de libellé manquant

### Requirement: Point refusé dans la clé d'un texte
La `key` d'un `TextLabel` MUST NOT être vide ni contenir un point, le séparateur des noms qualifiés. Sinon, l'ouverture échoue avec une erreur qui cite la clé.

#### Scenario: Clé avec un point
- **WHEN** un `TextLabel` a la clé `menu.fichier`
- **THEN** l'ouverture échoue avec une erreur qui cite `menu.fichier`

#### Scenario: Clé avec un tiret
- **WHEN** un `TextLabel` a la clé `menu-fichier`
- **THEN** cette clé est acceptée

### Requirement: Libellé d'élément qui ne désigne rien
Au lancement, un `ElementLabel` dont l'`element` ne désigne aucun élément du modèle, ou dont la `class` est inconnue ou n'a pas la propriété désignée, SHALL produire un seul avertissement, qui cite l'élément et, si elle est déclarée, la classe, sans empêcher l'ouverture. Ce libellé ne nomme rien.

#### Scenario: Faute de frappe
- **WHEN** un libellé désigne l'élément `Personne.nmo`, avec un texte dans chaque langue
- **THEN** l'application s'ouvre, avec un seul avertissement, qui cite `Personne.nmo`

#### Scenario: Attribut hérité nommé par la sous-classe
- **WHEN** `Employe` hérite de `Personne`, qui déclare `nom`, et qu'un libellé désigne l'élément `Employe.nom`
- **THEN** l'application s'ouvre, avec un avertissement qui cite `Employe.nom`

#### Scenario: Classe étrangère à la propriété
- **WHEN** un libellé désigne l'élément `Personne.nom` pour la `class` `Annuaire`
- **THEN** l'application s'ouvre, avec un avertissement qui cite `Personne.nom` et `Annuaire`

#### Scenario: Champ de contenu
- **WHEN** l'application de design est ouverte, dont un libellé désigne `Constraint.condition`
- **THEN** ce libellé ne produit aucun avertissement

### Requirement: Libellé d'élément ambigu
Au lancement, un `ElementLabel` dont l'`element` ou la `class` est un nom ambigu SHALL produire un avertissement qui cite ce nom et les noms complets qui conviennent, sans empêcher l'ouverture. Ce libellé ne nomme rien.

#### Scenario: Classe homonyme
- **WHEN** le modèle a les classes `annuaire.Personne` et `rh.Personne`, qui déclarent chacune `nom`, et qu'un libellé désigne l'élément `Personne.nom`
- **THEN** l'application s'ouvre, avec un avertissement qui cite `Personne.nom`, `annuaire.Personne.nom` et `rh.Personne.nom`

### Requirement: Texte que rien ne cite
Au lancement, un `TextLabel` que ni `app.json` ni une contrainte du modèle ne cite SHALL produire un seul avertissement, qui cite sa clé, sans empêcher l'ouverture.

#### Scenario: Texte sans usage
- **WHEN** dans une copie de l'annuaire, un `TextLabel` a la clé `annuaire-ttire`, avec un texte dans chaque langue
- **THEN** l'application s'ouvre, avec un seul avertissement, qui cite `annuaire-ttire`

#### Scenario: Textes cités
- **WHEN** l'annuaire et l'application de design sont ouverts, dont les textes sont cités par un titre de fenêtre, des groupes, des actions, des menus, des sources, des gabarits, des valeurs décrites et des contraintes
- **THEN** aucun de ces textes ne produit d'avertissement

#### Scenario: Texte cité par un jeu de présentations
- **WHEN** une clé n'est citée que par le gabarit d'une présentation d'un jeu nommé
- **THEN** son texte ne produit aucun avertissement

### Requirement: Libellé manquant d'un créateur
Au lancement, le `label` de chaque créateur SHALL produire un avertissement de libellé manquant s'il n'a pas de texte dans la langue courante, avec les mêmes règles que les autres libellés manquants.

#### Scenario: Titre manquant
- **WHEN** dans une copie de l'annuaire, un créateur a pour `label` la clé `nouvelle-personne`, sans texte
- **THEN** l'application s'ouvre, avec un avertissement qui cite `nouvelle-personne`, et le nom du bouton est `#nouvelle-personne#`
