# Spec Delta

## ADDED Requirements

### Requirement: Textes de la synchronisation des libellés
Le titre, les groupes, les boutons de la boîte de synchronisation, l'annonce des libellés supprimés avec un élément et les messages d'un texte à traduire ou d'un message de contrainte sans texte SHALL être des textes d'Ortelia, en français et en anglais, dans la langue courante, avec leurs pluriels.

#### Scenario: Boîte en français
- **WHEN** la langue courante est `fr`, et que deux éléments n'ont pas de libellé
- **THEN** la case du premier groupe a pour texte `Créer 2 libellés manquants`

#### Scenario: Un seul libellé
- **WHEN** la langue courante est `en`, et qu'un seul élément n'a pas de libellé
- **THEN** la case du premier groupe a pour texte `Create 1 missing label`
