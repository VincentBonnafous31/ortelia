## ADDED Requirements

### Requirement: Suivi de la sélection d'une table
Le widget `Table` SHALL accepter une clé facultative `followSelection`, un booléen, avec les règles de celle d'un arbre : sa présence donne à la table le bouton de suivi de la sélection, et sa valeur l'état initial de ce bouton (voir `table-view`). Une table qui la déclare MUST recevoir au moins un canal. Sinon, la vérification échoue avec une erreur qui cite la vue et `followSelection`.

#### Scenario: Table qui suit la sélection
- **WHEN** le widget table de la vue `personnes` déclare `"receive": ["selection"]` et `"followSelection": true`
- **THEN** la vérification réussit, et la table a le bouton de suivi, actif à l'ouverture

#### Scenario: Table qui suit sans canal reçu
- **WHEN** le widget table de la vue `personnes` déclare `"followSelection": true` et aucun `receive`
- **THEN** la vérification échoue avec une erreur qui cite `personnes` et `followSelection`

### Requirement: Données d'une table depuis l'objet reçu
Le widget `Table` SHALL accepter une clé facultative `from`, le nom d'une classe du modèle, abstraite ou non : le chemin `data` part alors de l'objet de cette classe que la table reçoit, et non de la racine (voir `table-view`). Il suit les mêmes règles, depuis cette classe. Une classe inconnue SHALL faire échouer la vérification, avec une erreur qui cite la vue et la classe. Une table qui déclare `from` MUST recevoir au moins un canal ; sinon, la vérification échoue avec une erreur qui cite la vue et `from`.

#### Scenario: Mesures du capteur reçu
- **WHEN** le widget d'une vue table déclare `"from": "Capteur"`, `"data": "/mesures"` et un canal reçu
- **THEN** la vérification réussit, et la classe affichée est `Mesure`

#### Scenario: Liste d'une autre classe
- **WHEN** le même widget a pour données `/stations`, une liste de la racine
- **THEN** la vérification échoue avec une erreur qui cite la vue, `stations` et `Capteur`

#### Scenario: Classe de départ inconnue
- **WHEN** le widget de la vue `mesures` déclare `"from": "Capteurs"`
- **THEN** la vérification échoue avec une erreur qui cite `mesures` et `Capteurs`

#### Scenario: Départ sans canal reçu
- **WHEN** le widget de la vue `mesures` déclare `"from": "Capteur"` et aucun `receive`
- **THEN** la vérification échoue avec une erreur qui cite `mesures` et `from`

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.51`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.50"`
- **THEN** la lecture échoue avec une erreur qui cite `0.50` et `0.51`

### Requirement: Données d'une vue vérifiées contre le modèle
Le chemin `data` du widget `Table` d'une vue SHALL suivre la forme d'une cible de source : `/r1/…/rn`, depuis la classe de la racine, ou depuis celle que déclare `from` (voir « Données d'une table depuis l'objet reçu »). Les références intermédiaires MUST être des contenances simples, et la dernière MUST être une contenance multiple ; la classe affichée est son type. Une erreur cite la vue et le segment. Chaque vue table de la fenêtre, à toute profondeur dans les splits, SHALL être vérifiée.

#### Scenario: Données de l'annuaire
- **WHEN** le widget d'une vue table a pour données `/annuaire/personnes`
- **THEN** la vérification réussit, et la classe affichée est `Personne`

#### Scenario: Données qui ne sont pas une liste
- **WHEN** le widget d'une vue table a pour données `/annuaire`
- **THEN** la vérification échoue avec une erreur qui cite la vue et indique que `annuaire` n'est pas une liste

#### Scenario: Vue table dans un split imbriqué
- **WHEN** le widget d'une vue table `b`, enfant d'un split lui-même enfant du split de la fenêtre, a pour données `/annuaire/persones`
- **THEN** la vérification échoue avec une erreur qui cite la vue `b` et `persones`

### Requirement: Suivi de la sélection d'un arbre
Le widget `Tree` SHALL accepter une clé facultative `followSelection`, un booléen : sa présence donne à l'arbre le bouton de suivi de la sélection, et sa valeur l'état initial de ce bouton (voir `tree-view`). Un arbre qui déclare `followSelection` MUST recevoir au moins un canal. Sinon, la vérification échoue avec une erreur qui cite la vue et `followSelection`. Une table l'accepte aussi (voir « Suivi de la sélection d'une table »). Un formulaire, une vue vide et la vue elle-même MUST NOT avoir cette clé.

#### Scenario: Arbre qui suit la sélection
- **WHEN** le widget arbre de la vue `arbre` déclare `"receive": ["selection"]` et `"followSelection": true`
- **THEN** la vérification réussit, et l'arbre a le bouton de suivi, actif à l'ouverture

#### Scenario: Suivi sans canal reçu
- **WHEN** le widget arbre de la vue `arbre` déclare `"followSelection": true` et aucun `receive`
- **THEN** la vérification échoue avec une erreur qui cite `arbre` et `followSelection`

#### Scenario: Suivi sur une table
- **WHEN** le widget table de la vue `personnes` déclare un canal reçu et `"followSelection": true`
- **THEN** la vérification réussit, et la table a le bouton de suivi

#### Scenario: Suivi sur un formulaire
- **WHEN** le widget formulaire de la vue `proprietes` déclare `"followSelection": true`
- **THEN** la lecture échoue avec une erreur qui cite `followSelection`

#### Scenario: Arbre sans la clé
- **WHEN** le widget arbre de la vue `arbre` de l'annuaire ne déclare pas `followSelection`
- **THEN** la lecture réussit, et l'arbre n'a pas de bouton de suivi

### Requirement: Restrictions d'une table du document des problèmes
Une table du document des problèmes MUST NOT avoir de clé `from`, `receive`, `followSelection`, `toolbar`, `contextMenu` ni `presentations` : elle ne reçoit aucune sélection, aucune action ne s'y applique, et ses colonnes sont celles d'Ortelia. Sinon, la vérification échoue avec une erreur qui cite la vue et la clé. Elle SHALL accepter `send`.

#### Scenario: Table des problèmes qui reçoit
- **WHEN** le widget de la vue table `problemes`, du document des problèmes, déclare `"receive": ["selection"]`
- **THEN** la vérification échoue avec une erreur qui cite `problemes` et `receive`

#### Scenario: Bandeau d'une table des problèmes
- **WHEN** le widget de la vue table `problemes`, du document des problèmes, déclare un `toolbar`
- **THEN** la vérification échoue avec une erreur qui cite `problemes` et `toolbar`

#### Scenario: Table des problèmes qui envoie
- **WHEN** le widget de la vue table `problemes`, du document des problèmes, déclare `"send": "selection"`
- **THEN** la vérification réussit, et le widget de `problemes` envoie sur `selection`
