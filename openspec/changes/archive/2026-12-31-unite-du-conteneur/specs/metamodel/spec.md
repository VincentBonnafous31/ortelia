## MODIFIED Requirements

### Requirement: Version du format des fichiers de modèle
La valeur de `formatVersion` d'un fichier de modèle MUST être `0.12`. Une autre version MUST être refusée, avec une erreur qui cite le fichier, la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Version inconnue
- **WHEN** un fichier de modèle déclare `"formatVersion": "0.11"`
- **THEN** la lecture échoue avec une erreur qui cite le fichier, `0.11` et `0.12`

## ADDED Requirements

### Requirement: Unité déclarée sur un conteneur
Un attribut SHALL pouvoir déclarer `unitFrom`, avec une classe (`of`) et le nom d'un de ses attributs (`path`), hérité ou non. Une classe inconnue, un attribut que la classe n'a pas, ou qui n'est pas de type `String`, MUST être refusé avec une erreur qui cite la classe et l'attribut. Un attribut MUST NOT déclarer à la fois `unit` et `unitFrom`. L'unité de son type de donnée SHALL être ignorée.

#### Scenario: Unité du capteur
- **WHEN** l'attribut `valeur` de `Releve` déclare `"unitFrom": { "of": "Capteur", "path": "unite" }`
- **THEN** le modèle compilé donne pour `valeur` l'attribut `unite` de `Capteur`, et aucune unité fixe

#### Scenario: Attribut absent
- **WHEN** `unitFrom` cite l'attribut `unites`, que `Capteur` n'a pas
- **THEN** la compilation échoue avec une erreur qui cite `Capteur` et `unites`

#### Scenario: Attribut qui n'est pas un texte
- **WHEN** `unitFrom` cite l'attribut `frequence_s`, de type `Int`
- **THEN** la compilation échoue avec une erreur qui cite `frequence_s`

#### Scenario: Deux unités
- **WHEN** un attribut déclare `unit` et `unitFrom`
- **THEN** la compilation échoue avec une erreur qui cite cet attribut
