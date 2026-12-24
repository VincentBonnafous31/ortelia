## MODIFIED Requirements

### Requirement: Source d'un sélecteur
L'objet source d'un sélecteur à clé `source` SHALL être celui qu'elle désigne : un chemin absolu depuis la racine (`/`, ou `/r1/…/rn`, références simples de contenance), l'objet montré par le formulaire (`.`) ou son conteneur (`..`). L'objet montré est celui du formulaire, même pour un champ d'une ligne de contenu. Sans objet source, le bouton de choix est désactivé.

#### Scenario: Conteneur de l'objet montré
- **WHEN** la vue formulaire de l'éditeur montre la contrainte `bornes`, contenue par la classe `Feature`, et qu'un sélecteur de source `..` est ouvert depuis une ligne de sa condition, à n'importe quelle profondeur
- **THEN** la racine de l'arbre est la classe `Feature`

#### Scenario: Chemin absolu
- **WHEN** un sélecteur de source `/model` est ouvert dans l'éditeur
- **THEN** la racine de l'arbre est le modèle édité

### Requirement: Lignes choisissables
Une ligne SHALL être choisissable si la classe de son objet est l'une des classes choisissables du sélecteur, ou une de leurs sous-classes, et que la condition facultative de cette entrée est vraie pour l'objet. Dans une réponse `Objects`, l'objet MUST aussi être visible depuis l'objet du champ, au sens de la liste d'une référence (voir `form-editing`, « Cibles proposées ») ; un chemin d'une réponse `Path` ou `DataPath` traverse les références et n'est pas filtré ainsi. Dans une réponse `Path` ou `DataPath`, une ligne MUST aussi avoir, comme chaque ligne entre la racine et elle, un identifiant sans le séparateur du chemin (`.` ou `/`). La racine n'est choisissable que dans une réponse `DataPath`, aux mêmes conditions de classe. Une ligne qui n'est pas choisissable reste montrée, avec ses enfants.

#### Scenario: Identifiant avec le séparateur
- **WHEN** la boîte d'un sélecteur de réponse `DataPath` montre un objet identifié `kg/m`
- **THEN** sa ligne n'est pas choisissable

#### Scenario: Attribut seul choisissable
- **WHEN** le sélecteur n'accepte que `Attribute`, et que la boîte montre la classe `DataType`
- **THEN** les lignes `name` et `pattern` sont choisissables, et la ligne `baseType` ne l'est pas

#### Scenario: Référence simple
- **WHEN** le sélecteur n'accepte que `Reference` avec une condition vraie pour une borne supérieure absente ou 1, et que la boîte montre la classe `Class`
- **THEN** la ligne `superClass` est choisissable, et la ligne `attributes` ne l'est pas

#### Scenario: Classe d'un modèle non importé
- **WHEN** le modèle édité importe `rh.model.json`, qui importe `commun.model.json`, et que la boîte des classes est ouverte pour la super-classe d'une classe du modèle édité
- **THEN** les classes de `rh.model.json` sont choisissables, et celles de `commun.model.json` sont montrées sans être choisissables

### Requirement: Valeur actuelle à l'ouverture
À l'ouverture, la valeur actuelle du champ, dans la copie de travail, SHALL être dépliée et sélectionnée. Pour une réponse `Path`, chaque segment du texte, ou du chemin de données pour `DataPath` (`/` désignant la racine), est cherché parmi les enfants de la ligne précédente par l'identifiant de leur objet, le premier dans l'ordre ; pour une réponse `Objects`, la cible est cherchée en descendant de la racine par ses conteneurs. Les lignes trouvées sont dépliées ; si tout n'est pas trouvé, aucune ligne n'est sélectionnée.

#### Scenario: Chemin pointé retrouvé
- **WHEN** la boîte est ouverte depuis le champ `Chemin` de valeur `baseType.name`, dans la contrainte `facetteMotif` de `DataType`
- **THEN** la ligne `baseType` est dépliée, et la ligne `name` qui est sous elle est sélectionnée

#### Scenario: Chemin introuvable
- **WHEN** la boîte est ouverte depuis un champ `Chemin` de valeur `baseType.inconnu`
- **THEN** la ligne `baseType` est dépliée, et aucune ligne n'est sélectionnée

#### Scenario: Classe actuelle
- **WHEN** la boîte d'un sélecteur de source `/model` est ouverte depuis le champ `Super-classe` d'une classe dont la super-classe est `Type`, du package `ortelia`
- **THEN** le modèle et le package `ortelia` sont dépliés, et la ligne `Type` est sélectionnée

## ADDED Requirements

### Requirement: Origines d'un sélecteur
L'objet source d'un sélecteur à clé `origins` SHALL être cherché depuis l'objet du champ, celui de la ligne pour un champ d'une ligne de contenu : de conteneur en conteneur, lui compris, le premier objet dont la classe est celle d'une origine, ou une de ses sous-classes, puis l'objet qu'atteint le chemin de cette origine. La copie de travail SHALL compter : une référence choisie sans appliquer est suivie. Si aucun conteneur ne convient, ou si le chemin n'atteint rien, le bouton est désactivé.

#### Scenario: Colonne d'une présentation
- **WHEN** dans l'annuaire en mode design, on ouvre la boîte du champ `Chemin` d'une colonne de `Présentation : Personne`
- **THEN** la racine de l'arbre est la classe `Personne`

#### Scenario: Conteneur le plus proche
- **WHEN** un sélecteur de la configuration accepte la classe `Attribute` sous une condition, et que l'on ouvre la boîte du `Chemin` de cette condition
- **THEN** la racine de l'arbre est la classe `Attribute`, celle de l'entrée choisissable

#### Scenario: Classe choisie sans appliquer
- **WHEN** une action `Create` sans classe contenante reçoit `Annuaire` dans son formulaire, sans appliquer
- **THEN** le bouton de choix de sa référence devient actif, et la racine de sa boîte est la classe `Annuaire`

#### Scenario: Présentation sans classe
- **WHEN** une présentation n'a pas de classe
- **THEN** le bouton de choix du chemin de ses colonnes est désactivé

### Requirement: Réponse en chemin de données
Pour un sélecteur de réponse `DataPath`, « Choisir » SHALL donner les identifiants des objets des lignes entre la racine, exclue, et la ligne choisie, comprise, chacun précédé de `/`. La racine choisie donne `/`.

#### Scenario: Données d'une table
- **WHEN** dans la boîte des données de la vue `personnes`, on choisit la ligne `personnes` sous la ligne `annuaire`
- **THEN** la réponse est `/annuaire/personnes`

#### Scenario: Racine choisie
- **WHEN** dans la boîte des données de la vue `arbre`, on choisit la racine de l'arbre, la classe `Racine`
- **THEN** la réponse est `/`

### Requirement: Chemin qui suit un renommage
Quand Appliquer change l'identifiant d'un objet, chaque valeur du document qui se choisit par un sélecteur de réponse `Path` ou `DataPath`, et dont le chemin passait par cet objet, SHALL recevoir le nouvel identifiant à la place de l'ancien, dans la même transaction. Seul un chemin dont tous les segments étaient trouvés avant la modification SHALL être suivi, dans une source modifiable, et si le sélecteur a des origines ou part de la racine : un sélecteur de source `.` ou `..` part de l'objet qu'un formulaire montre. Le renommage d'un objet dans une ligne de contenu SHALL NOT être suivi. Un identifiant vidé, ou qui contient le séparateur du chemin, SHALL NOT être suivi, ni un renommage dont l'ancien ou le nouveau nom est aussi celui d'un autre objet au même endroit. Un chemin changé dans la même copie de travail SHALL suivre aussi.

#### Scenario: Segment du milieu
- **WHEN** dans le métamodèle ouvert comme modèle édité, la référence `baseType` de `DataType` est renommée `base`
- **THEN** le chemin `baseType.name` de la contrainte `facetteMotif` devient `base.name`

#### Scenario: Homonyme d'une autre classe
- **WHEN** deux classes ont chacune un attribut `nom`, et que celui de la première est renommé
- **THEN** seuls les chemins qui partent de la première classe changent

#### Scenario: Attribut hérité
- **WHEN** une colonne montre un attribut déclaré par la super-classe de la classe de la présentation, et que cet attribut est renommé
- **THEN** le chemin de la colonne reçoit le nouveau nom

#### Scenario: Nom déjà pris
- **WHEN** l'attribut `prenom` de `Personne` est renommé `nom`, appliqué, puis renommé `autre` et appliqué
- **THEN** aucun chemin ne change, ni à l'un ni à l'autre, et ceux qui citent `prenom` sont en erreur

#### Scenario: Chemin changé dans le même Appliquer
- **WHEN** dans un formulaire, on renomme l'objet montré et l'on choisit cet objet comme chemin d'une ligne de son contenu, puis on applique
- **THEN** le chemin de la ligne a le nouveau nom

#### Scenario: Chemin déjà faux
- **WHEN** une colonne a le chemin `inconnu`, et qu'un attribut est renommé
- **THEN** ce chemin ne change pas
