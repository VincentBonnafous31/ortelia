## ADDED Requirements

### Requirement: Changement de lien enregistré
Une transaction SHALL pouvoir donner pour cible à une référence non contenante simple un objet vivant de sa classe cible ou d'une sous-classe, ou la vider. Le changement SHALL être enregistré avec l'objet, la référence, l'ancien lien et le nouveau, chacun valant un objet, l'identifiant gardé d'une référence non résolue, ou rien. Donner à une référence le lien qu'elle a déjà MUST NOT rien enregistrer. Une cible d'une autre classe, ou un objet supprimé, MUST être refusé sans rien enregistrer, et la référence garde son lien.

#### Scenario: Ancien et nouveau lien
- **WHEN** une transaction donne à la référence `type` d'un article, qui désigne le type `String`, le type `Texte`
- **THEN** le journal contient un changement de lien sur cet article et la référence `type`, d'ancien lien `String` et de nouveau lien `Texte`

#### Scenario: Référence non résolue remplacée
- **WHEN** une transaction donne le type `String` à la référence `type` d'un article, non résolue avec l'identifiant `Inconnu`
- **THEN** le journal contient un changement de lien dont l'ancien lien est l'identifiant gardé `Inconnu`, et la référence désigne `String`

#### Scenario: Lien vidé
- **WHEN** une transaction vide la référence `type` d'un article qui désigne `String`
- **THEN** la référence est vide, et le journal contient un changement de lien d'ancien lien `String` et sans nouveau lien

#### Scenario: Lien inchangé
- **WHEN** une transaction donne à la référence `type` d'un article le type `String` qu'elle désigne déjà, et ne fait rien d'autre
- **THEN** la révision et le journal sont inchangés

#### Scenario: Cible d'une autre classe refusée
- **WHEN** une transaction donne pour `type` à un article un autre article
- **THEN** l'opération échoue, la référence désigne toujours son type, et le journal ne reçoit aucun changement pour cette opération

#### Scenario: Cible supprimée refusée
- **WHEN** une transaction donne pour `type` à un article un type supprimé auparavant
- **THEN** l'opération échoue, et la référence garde son lien
