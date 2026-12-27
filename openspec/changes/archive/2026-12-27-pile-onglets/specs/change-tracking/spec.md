## ADDED Requirements

### Requirement: Lien déplacé
Une transaction SHALL pouvoir faire passer le lien d'une référence non contenante simple d'un objet à un autre de la même classe déclarante : le second objet reçoit le lien, même non résolu, et la référence du premier est vidée. Le journal SHALL enregistrer un changement de lien pour chacun des deux objets. Une référence vide MUST NOT rien changer.

#### Scenario: Lien non résolu déplacé
- **WHEN** l'objet `a` a une référence non résolue `Inconnu`, et l'objet `b` une référence vers `T`, puis qu'on déplace le lien de `a` vers `b`
- **THEN** la référence de `b` est non résolue, avec `Inconnu`, celle de `a` est vide, et le journal donne l'ancien et le nouveau lien des deux
