## MODIFIED Requirements

### Requirement: Cibles proposées
La liste ouverte d'une référence non contenante simple SHALL proposer, chacun avec son icône et son libellé :
1. l'identifiant gardé d'une référence non résolue, marqué « (introuvable) », si la copie en a un ;
2. une entrée vide, si la référence est facultative (borne inférieure 0) ;
3. les objets vivants de la classe cible de la référence et de ses sous-classes, toutes sources confondues, sources en lecture seule comprises, dans l'ordre du document (parcours en profondeur des contenances depuis la racine), qui sont visibles depuis l'objet montré.

Un objet est visible depuis l'objet montré si l'un des deux n'est dans aucun modèle d'Ortelia du document, ou si son modèle est celui de l'objet montré ou un modèle que l'un des imports directs de celui-ci désigne (voir `model-analysis`). Dans un document sans modèle d'Ortelia, ou sans correspondance des imports, tout objet est visible. Aucun autre candidat n'est écarté, pas même l'objet montré. La cible actuelle reste montrée dans la liste fermée même si elle n'est pas visible.

#### Scenario: Candidats du type d'un attribut
- **WHEN** l'éditeur de modèles montre l'attribut `taille` de `Personne`, et que l'on ouvre la liste du champ `Type`
- **THEN** elle propose, dans cet ordre et sans entrée vide : `Énuméré : SituationFamiliale`, `Type de donnée : TexteLong`, `Type de base : String`, `Type de base : Int`, `Type de base : Float`, `Type de base : Boolean`, `Type de base : Date` et `Type de base : DateTime`

#### Scenario: Candidats d'une super-classe
- **WHEN** l'éditeur de modèles montre la classe `Personne`, et que l'on ouvre la liste du champ `Super-classe`
- **THEN** elle propose une entrée vide, puis `Classe : Racine`, `Classe : Annuaire` et `Classe : Personne`

#### Scenario: Classes d'un modèle importé proposées
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `editor.model.json`, montre la référence `model` de `Workspace`, et que l'on ouvre la liste du champ `Type`
- **THEN** elle propose les classes `Workspace` et `BaseTypes` du modèle édité, puis les classes du métamodèle importé, dont `Model`

#### Scenario: Classes d'un import d'un import écartées
- **WHEN** le modèle édité importe `rh.model.json`, qui importe `commun.model.json`, et que l'on ouvre la liste du champ `Type` d'une référence du modèle édité
- **THEN** elle propose les classes du modèle édité et de `rh.model.json`, et aucune de `commun.model.json`
