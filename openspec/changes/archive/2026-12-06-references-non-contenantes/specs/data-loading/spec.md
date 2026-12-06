## MODIFIED Requirements

### Requirement: Lecture JSON avec la correspondance identité
Le lecteur JSON SHALL lire en flux un fichier, sans construire d'arbre intermédiaire. La valeur du fichier est un objet JSON quand la branche visée est la racine ou une référence simple, et un tableau d'objets JSON quand c'est une liste. Une clé porte le nom d'un attribut ou d'une référence de la classe de l'objet. Une référence de contenance multiple est un tableau JSON d'objets, une référence de contenance simple un objet JSON. Une référence non contenante simple est un texte, l'identifiant de sa cible ; une référence non contenante multiple, un tableau de textes ; le lecteur garde ces identifiants, résolus après la lecture de toutes les sources (voir `object-references`). Une valeur JSON `null` laisse l'attribut non renseigné, ou la référence vide.

#### Scenario: Fichier d'exemple du réseau
- **WHEN** le lecteur charge `examples/reseau-meteo/reseau-exemple.json` pour la racine, avec le modèle `examples/reseau-meteo/reseau.model.json`
- **THEN** le fragment contient les stations, équipements, mesures, interventions, zones et mailles du fichier, avec leurs classes et les valeurs de leurs attributs

#### Scenario: Fichier des personnes
- **WHEN** le lecteur charge `examples/annuaire/personnes.json` pour la branche `personnes`
- **THEN** le fragment contient dix objets de tête de classe `Personne`, dans l'ordre du fichier, avec les valeurs de leurs attributs

#### Scenario: Objet au lieu d'un tableau
- **WHEN** le lecteur charge pour la branche `personnes` un fichier dont la valeur est un objet JSON
- **THEN** le chargement est refusé avec une erreur qui indique qu'un tableau était attendu

#### Scenario: Référence non contenante lue
- **WHEN** le lecteur charge `examples/annuaire/annuaire.model.json` avec le métamodèle, pour la branche `/model` de l'éditeur
- **THEN** la référence `type` de l'attribut `nom` de `Personne` garde l'identifiant `String`, à résoudre

#### Scenario: Objet au lieu d'un identifiant
- **WHEN** dans un fichier de modèle lu avec le métamodèle, une classe a pour `superClass` l'objet JSON `{ "name": "Feature" }`
- **THEN** le chargement est refusé avec une erreur qui indique qu'un texte était attendu, avec le chemin de la donnée
