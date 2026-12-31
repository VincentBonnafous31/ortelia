## ADDED Requirements

### Requirement: Seuils d'une courbe dans l'application de design
La fiche d'un widget `Chart` SHALL avoir un onglet pour ses seuils, où l'on en ajoute et en retire. La classe et l'attribut d'un seuil, son unité et son texte SHALL avoir le bouton de choix des mêmes propriétés d'une colonne et d'un filtre préparé ; la boîte de `path` ne rend choisissables que les attributs de la classe `of`, hérités compris. Renommer dans le modèle édité l'attribut d'un seuil SHALL le changer aussi dans la configuration.

#### Scenario: Seuil fixe ajouté
- **WHEN** l'on ajoute à une courbe un seuil fixe, avec un texte neuf, la valeur 5 et l'unité `degC` choisie dans la boîte
- **THEN** la configuration est sans erreur, et la fenêtre principale trace la ligne

#### Scenario: Attribut d'un seuil choisi
- **WHEN** l'on ouvre la boîte de `path` d'un seuil de classe `Thermometre`
- **THEN** `plage_max` et `frequence_s`, hérité de `Capteur`, y sont choisissables

#### Scenario: Attribut renommé
- **WHEN** l'on renomme l'attribut `plage_max` de `Thermometre` en `maximum`
- **THEN** le seuil a `path` valant `maximum`, et la configuration est sans erreur

### Requirement: Couleur des points dans l'application de design
La fiche d'une série SHALL montrer ses règles de couleur comme celle d'une colonne montre celles de son style. Les chemins de leurs conditions SHALL se choisir dans la classe de la série, et suivre un attribut renommé.

#### Scenario: Chemin d'une condition choisi
- **WHEN** l'on ouvre la boîte du chemin d'une condition d'une règle d'une série `Releve`
- **THEN** `qualite` y est choisissable

#### Scenario: Attribut d'une condition renommé
- **WHEN** l'on renomme l'attribut `qualite` de `Releve` en `fiabilite`
- **THEN** la condition a `path` valant `fiabilite`, et la configuration est sans erreur
