# Spec Delta

## ADDED Requirements

### Requirement: Bouton de synchronisation
La table des libellés SHALL avoir au-dessus d'elle, après ses propres boutons, le bouton « Synchroniser… » (« Synchronize… » en anglais), qui ouvre la boîte de synchronisation (voir `label-sync`).

#### Scenario: Boîte ouverte
- **WHEN** l'on sélectionne « Libellés » dans l'annuaire en mode design, puis clique sur « Synchroniser… »
- **THEN** la boîte « Synchroniser les libellés » s'ouvre, et la configuration n'a pas changé

### Requirement: Texte à traduire signalé
Dans la fenêtre de design, un libellé qui n'a pas de texte, ou un texte vide, dans une ou plusieurs langues déclarées SHALL avoir un seul problème de sévérité information, qui cite ces langues. Il SHALL NOT figer l'aperçu ni empêcher d'enregistrer.

#### Scenario: Texte anglais absent
- **WHEN** l'on crée l'attribut `surnom` de `Personne`, et que son libellé n'a qu'un texte français
- **THEN** la table des problèmes a une information sur ce libellé, qui cite `en`

#### Scenario: Langue ajoutée
- **WHEN** l'on ajoute la langue `es` à l'annuaire, puis applique
- **THEN** chaque libellé a une information qui cite `es`, et la fenêtre principale propose l'espagnol

#### Scenario: Texte donné
- **WHEN** l'on tape le texte anglais du libellé de `Personne.surnom`, puis applique
- **THEN** ce libellé n'a plus de problème
