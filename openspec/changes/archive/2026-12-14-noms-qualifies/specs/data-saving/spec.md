## MODIFIED Requirements

### Requirement: Classe concrète écrite par `_type_`
Quand la classe déclarée de la référence qui contient un objet a des sous-classes, l'objet SHALL être écrit avec la clé `_type_`, en première clé, qui donne la forme écrite du nom de sa classe concrète parmi les classes du modèle (voir `qualified-names`). Sinon, `_type_` SHALL être omis.

#### Scenario: Liste polymorphe
- **WHEN** le fichier `examples/reseau-meteo/reseau-exemple.json` est lu puis écrit
- **THEN** chaque équipement a pour première clé `_type_` avec le nom de sa classe (`Thermometre`…), et les personnes de l'annuaire écrit n'ont pas de clé `_type_`

#### Scenario: Classe homonyme
- **WHEN** le modèle a les classes `a.Capteur` et `b.Capteur`, et qu'un objet de classe `b.Capteur` est écrit dans une liste polymorphe
- **THEN** il a pour `_type_` la valeur `b.Capteur`
