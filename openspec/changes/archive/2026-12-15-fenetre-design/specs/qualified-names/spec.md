## MODIFIED Requirements

### Requirement: Nom complet d'un objet
Le nom complet d'un objet SHALL être la suite des identifiants de ses contenants qui en ont un, du plus lointain au plus proche, puis le sien, séparés par `.`. Un contenant sans attribut identifiant, ou dont l'identifiant est vide, n'y figure pas. Dans un fichier de modèle, les contenants identifiés d'une classe, d'un énuméré ou d'un type de donnée sont ses packages ; un type de base a son nom pour nom complet.

#### Scenario: Classe dans un package
- **WHEN** l'éditeur de modèles ouvre `examples/annuaire/annuaire.model.json`
- **THEN** la classe `Personne` a pour nom complet `annuaire.Personne`, et son attribut `nom` `annuaire.Personne.nom`

#### Scenario: Contenant sans identifiant
- **WHEN** l'éditeur de modèles est ouvert
- **THEN** le type de base `String`, contenu par un objet `BaseTypes` sans identifiant, a pour nom complet `String`

#### Scenario: Packages imbriqués
- **WHEN** un modèle déclare le package `rh` qui contient le package `paie`, qui contient la classe `Bulletin`
- **THEN** la classe a pour nom complet `rh.paie.Bulletin`
