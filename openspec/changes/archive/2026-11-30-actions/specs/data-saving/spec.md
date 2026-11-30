## ADDED Requirements

### Requirement: Source dont l'objet qui tient la branche est supprimé
Quand l'objet qui tient la branche d'une source chargée, ou l'un de ses ancêtres, est supprimé, la source SHALL être considérée comme modifiée, et Enregistrer SHALL l'écrire comme une branche vide : `[]` pour une liste. Enregistrer MUST NOT échouer ni s'interrompre dans ce cas.

#### Scenario: Annuaire supprimé
- **WHEN** l'annuaire est ouvert depuis une copie dans un dossier temporaire, que l'objet `Annuaire` est supprimé, puis qu'on enregistre
- **THEN** `personnes.json` contient une liste vide, et l'annuaire rouvert a un annuaire sans personne

#### Scenario: Personne ajoutée puis annuaire supprimé
- **WHEN** l'annuaire est ouvert depuis une copie, qu'une personne est ajoutée, que l'objet `Annuaire` est supprimé, puis qu'on enregistre
- **THEN** l'enregistrement réussit, `personnes.json` contient une liste vide, et l'application n'a plus de modification non enregistrée
