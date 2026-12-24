## MODIFIED Requirements

### Requirement: Erreur de compilation située
Chaque erreur de compilation SHALL être rattachée à l'objet du document qui la cause et, quand elle porte sur une propriété, à cette propriété. Une erreur d'une condition de contrainte SHALL être rattachée à la condition fautive, objet contenu par la contrainte, et à sa propriété en cause (chemin, valeur, opérateur ou classe). Une erreur qui ne porte sur aucun objet précis est rattachée au modèle.

#### Scenario: Propriété déclarée deux fois
- **WHEN** dans l'éditeur, on renomme l'attribut `prenom` de `Personne` en `nom` et applique
- **THEN** les deux attributs `nom` ont chacun le seul problème d'identifiant en double sur `name`, qui l'emporte sur l'erreur de compilation

#### Scenario: Attribut multivalué
- **WHEN** dans l'éditeur, on donne à l'attribut `notes` de `Personne` la borne supérieure `-1` et applique
- **THEN** l'attribut `notes` a une erreur de compilation sur `upperBound`

#### Scenario: Valeur par défaut illisible
- **WHEN** dans l'éditeur, on donne à l'attribut `nombre_enfants` de `Personne` la valeur par défaut `deux` et applique
- **THEN** l'attribut `nombre_enfants` a une erreur de compilation sur `defaultValue`

#### Scenario: Chemin d'une condition qui ne désigne plus rien
- **WHEN** l'éditeur est ouvert sur une copie de `examples` où la classe `Personne` de `annuaire.model.json` a une contrainte dont la condition est une comparaison `Compare` de chemin `nom`, puis on supprime l'attribut `nom` de `Personne` en gardant les identifiants
- **THEN** l'objet `Compare` a une erreur de compilation sur `path`, et la contrainte elle-même n'en a pas
