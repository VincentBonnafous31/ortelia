# Spec Delta

## ADDED Requirements

### Requirement: Textes de l'aperçu
Les textes de l'aperçu SHALL être, en français et en anglais : « Aperçu non à jour » (`Preview not up to date`), qui est aussi le titre de la boîte de ses raisons, le nombre d'erreurs des modèles, le nombre de valeurs absentes de l'aperçu, accordé, et les textes et boutons des boîtes d'enregistrement du modèle et des données.

#### Scenario: Pluriel des valeurs absentes
- **WHEN** une valeur, puis neuf, sont absentes de l'aperçu, en français
- **THEN** les textes sont `1 valeur absente de l'aperçu` et `9 valeurs absentes de l'aperçu`

#### Scenario: Aperçu figé en anglais
- **WHEN** l'annuaire, en anglais, a un aperçu figé
- **THEN** la barre d'état montre `Preview not up to date`
