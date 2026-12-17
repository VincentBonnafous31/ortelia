# Spec Delta

## MODIFIED Requirements

### Requirement: Rapprochement des codes de langue
Une langue du système SHALL se rapprocher d'une langue de `languages` d'abord par le code entier, puis par la seule langue, la partie qui précède le premier `-` ou `_`. La casse et le séparateur `-` ou `_` SHALL NOT compter. Le code exact SHALL l'emporter sur la langue seule, et la première langue de `languages` qui convient SHALL être retenue.

#### Scenario: Langue seule
- **WHEN** l'application déclare les langues `fr` puis `en`, et que la langue du système est `fr-CA`
- **THEN** la langue courante est `fr`

#### Scenario: Code exact préféré
- **WHEN** l'application déclare les langues `fr-FR` puis `fr-CA`, et que la langue du système est `fr_CA`
- **THEN** la langue courante est `fr-CA`

#### Scenario: Langue régionale de l'application
- **WHEN** l'application déclare les langues `en-GB` puis `fr`, et que la langue du système est `en-US`
- **THEN** la langue courante est `en-GB`
