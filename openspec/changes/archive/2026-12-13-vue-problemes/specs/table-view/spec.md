# Spec Delta

## MODIFIED Requirements

### Requirement: Envoi de la sélection
Une table qui a un canal d'envoi SHALL y envoyer un événement `Select` à chaque changement de sa sélection, par l'utilisateur ou par le retrait d'objets du document. Les objets SHALL y être dans l'ordre de la liste du document. Elle MUST NOT envoyer d'événement quand sa sélection ne change pas. Une table du document des problèmes envoie les objets fautifs, et seulement aux changements faits par l'utilisateur (voir `problems-view`).

#### Scenario: Plage dans l'ordre du document
- **WHEN** l'annuaire est trié par `nom`, qu'on clique sur la ligne de `Dupont`, puis qu'on fait Maj+clic sur celle de `Lefebvre`
- **THEN** le dernier événement envoyé porte `Dupont`, `Durand`, `Lefebvre` et `Garcia`, dans l'ordre du fichier `personnes.json`

#### Scenario: Clic sur la ligne déjà sélectionnée
- **WHEN** `Dupont` est seul sélectionné, et qu'on clique de nouveau sur sa ligne
- **THEN** la table n'envoie aucun événement

#### Scenario: Retrait envoyé
- **WHEN** `Dupont` et `Martin` sont sélectionnés, puis qu'une transaction du document supprime `Dupont`
- **THEN** à la préparation suivante, la table envoie un événement `Select` qui porte le seul objet `Martin`

#### Scenario: Problème retiré sans envoi
- **WHEN** dans l'éditeur, le problème d'un nom d'attribut invalide est sélectionné dans la table des problèmes, puis on corrige ce nom et applique
- **THEN** à la préparation suivante, la table des problèmes n'envoie aucun événement
