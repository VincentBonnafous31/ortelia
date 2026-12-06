## ADDED Requirements

### Requirement: Retrait d'un lien d'une liste enregistré
Une transaction SHALL pouvoir retirer une entrée d'une liste de références non contenantes : un lien ou une référence non résolue, à une position donnée. Le changement SHALL être enregistré avec l'objet, la référence, la position de l'entrée avant son retrait et l'entrée retirée (un objet, ou l'identifiant gardé d'une référence non résolue). Les autres entrées SHALL garder leur ordre. Une position hors de la liste MUST être refusée sans rien enregistrer.

#### Scenario: Entrée retirée
- **WHEN** une transaction retire l'entrée de position 1 de la liste `uses` d'un article qui désigne `String`, `Texte` et `Date`
- **THEN** la liste désigne `String` puis `Date`, et le journal contient un retrait de lien sur cet article et la référence `uses`, à la position 1, de l'entrée `Texte`

#### Scenario: Référence non résolue retirée
- **WHEN** une transaction retire de la liste `uses` d'un article son entrée non résolue d'identifiant `Inconnu`
- **THEN** la liste ne la contient plus, et l'entrée retirée enregistrée est l'identifiant gardé `Inconnu`

#### Scenario: Position hors de la liste
- **WHEN** une transaction retire l'entrée de position 5 d'une liste `uses` de deux entrées
- **THEN** l'opération échoue, la liste est inchangée, et le journal ne reçoit aucun changement pour cette opération
