## MODIFIED Requirements

### Requirement: Lignes choisissables
Une ligne SHALL être choisissable si la classe de son objet est l'une des classes choisissables du sélecteur, ou une de leurs sous-classes, et que la condition facultative de cette entrée est vraie pour l'objet. Dans une réponse `Objects`, l'objet MUST aussi être visible depuis l'objet du champ, au sens de la liste d'une référence (voir `form-editing`, « Cibles proposées ») ; un chemin d'une réponse `Path` traverse les références et n'est pas filtré ainsi. Dans une réponse `Path`, une ligne MUST aussi avoir, comme chaque ligne entre la racine et elle, un identifiant. La racine n'est jamais choisissable. Une ligne qui n'est pas choisissable reste montrée, avec ses enfants.

#### Scenario: Attribut seul choisissable
- **WHEN** le sélecteur n'accepte que `Attribute`, et que la boîte montre la classe `DataType`
- **THEN** les lignes `name` et `pattern` sont choisissables, et la ligne `baseType` ne l'est pas

#### Scenario: Référence simple
- **WHEN** le sélecteur n'accepte que `Reference` avec une condition vraie pour une borne supérieure absente ou 1, et que la boîte montre la classe `Class`
- **THEN** la ligne `superClass` est choisissable, et la ligne `attributes` ne l'est pas

#### Scenario: Classe d'un modèle non importé
- **WHEN** le modèle édité importe `rh.model.json`, qui importe `commun.model.json`, et que la boîte des classes est ouverte pour la super-classe d'une classe du modèle édité
- **THEN** les classes de `rh.model.json` sont choisissables, et celles de `commun.model.json` sont montrées sans être choisissables
