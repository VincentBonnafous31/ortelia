## ADDED Requirements

### Requirement: Cibles proposées
La liste ouverte d'une référence non contenante simple SHALL proposer, chacun avec son icône et son libellé :
1. l'identifiant gardé d'une référence non résolue, marqué « (introuvable) », si la copie en a un ;
2. une entrée vide, si la référence est facultative (borne inférieure 0) ;
3. les objets vivants de la classe cible de la référence et de ses sous-classes, toutes sources confondues, sources en lecture seule comprises, dans l'ordre du document (parcours en profondeur des contenances depuis la racine).

Aucun candidat n'est écarté, pas même l'objet montré.

#### Scenario: Candidats du type d'un attribut
- **WHEN** l'éditeur de modèles montre l'attribut `taille` de `Personne`, et que l'on ouvre la liste du champ `Type`
- **THEN** elle propose, dans cet ordre et sans entrée vide : `Énuméré : SituationFamiliale`, `Type de donnée : TexteLong`, `Type de base : String`, `Type de base : Int`, `Type de base : Float`, `Type de base : Boolean`, `Type de base : Date` et `Type de base : DateTime`

#### Scenario: Candidats d'une super-classe
- **WHEN** l'éditeur de modèles montre la classe `Personne`, et que l'on ouvre la liste du champ `Super-classe`
- **THEN** elle propose une entrée vide, puis `Classe : Racine`, `Classe : Annuaire` et `Classe : Personne`

### Requirement: Choix d'une cible
Choisir un objet dans la liste d'une référence non contenante simple SHALL en faire la cible de la copie, et l'entrée vide SHALL la vider ; choisir l'entrée de la référence non résolue SHALL NOT rien changer. La copie d'une référence est modifiée, appliquée et annulée comme la valeur d'un attribut : les boutons Appliquer et Annuler, la boîte « Modifications non appliquées » et Appliquer, qui écrit le lien dans la même transaction que les valeurs, en tiennent compte.

#### Scenario: Type choisi puis appliqué
- **WHEN** l'éditeur de modèles montre l'attribut `taille`, que l'on choisit `Type de base : Int` dans la liste du champ `Type`, puis que l'on applique
- **THEN** avant d'appliquer, la référence du document désigne toujours `Float` et les boutons sont actifs ; après, elle désigne `Int`, la révision a augmenté de un, et le nœud de l'attribut devient `Attribut taille : Int`

#### Scenario: Choix annulé
- **WHEN** l'éditeur de modèles montre l'attribut `taille`, que l'on choisit `Type de base : Int`, puis que l'on annule
- **THEN** la liste montre de nouveau `Type de base : Float`, et les boutons sont grisés

#### Scenario: Super-classe choisie puis vidée
- **WHEN** l'éditeur de modèles montre la classe `Personne`, que l'on choisit `Classe : Annuaire` dans la liste du champ `Super-classe` et applique, puis que l'on choisit l'entrée vide et applique
- **THEN** après le premier Appliquer, la classe `Personne` a pour super-classe `Annuaire` ; après le second, elle n'a plus de super-classe

#### Scenario: Référence non résolue remplacée
- **WHEN** après la suppression de la classe `Personne`, l'éditeur montre la référence `personnes` d'`Annuaire`, et que l'on ouvre la liste du champ `Type`
- **THEN** sa première entrée est `Personne (introuvable)`, suivie de `Classe : Racine` et `Classe : Annuaire` ; choisir `Classe : Annuaire` puis appliquer fait désigner `Annuaire` à la référence

#### Scenario: Choix depuis l'interface
- **WHEN** dans un test sans écran, l'éditeur montre l'attribut `taille`, que l'on clique sur la liste du champ `Type`, puis sur l'entrée `Type de base : Int`
- **THEN** l'interface émet l'intention de choisir le type de base `Int`, la liste montre `Type de base : Int` à l'image suivante, et le bouton Appliquer est actif
