# Spec Delta

## ADDED Requirements

### Requirement: Ajout d'un lien à une liste enregistré
Une transaction SHALL pouvoir ajouter un objet du document à la fin d'une liste de références non contenantes. Le changement SHALL être enregistré avec l'objet, la référence et la cible. Les autres entrées SHALL garder leur place. Une cible supprimée ou d'une classe que la référence n'accepte pas MUST être refusée sans rien enregistrer.

#### Scenario: Entrée ajoutée
- **WHEN** une transaction ajoute le type `Texte` à la liste `uses` d'un article
- **THEN** la liste finit par `Texte`, et le journal contient un ajout de lien sur cet article, la référence `uses` et ce type

#### Scenario: Classe refusée
- **WHEN** une transaction ajoute un article à la liste `uses`, qui désigne des types
- **THEN** l'opération échoue, la liste est inchangée, et le journal ne reçoit aucun changement pour cette opération
