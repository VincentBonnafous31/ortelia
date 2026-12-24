## MODIFIED Requirements

### Requirement: Textes de l'aperçu
Les textes de l'aperçu SHALL être, en français et en anglais : « Aperçu non à jour » (`Preview not up to date`), qui est aussi le titre de la boîte de ses raisons, le nombre d'erreurs des modèles, la phrase qui demande d'enregistrer d'abord une source, l'avertissement d'une application qui ne suit pas les fichiers enregistrés, le nombre de valeurs absentes de l'aperçu, accordé, et les textes et boutons des boîtes d'enregistrement du modèle et des données.

#### Scenario: Pluriel des valeurs absentes
- **WHEN** une valeur, puis neuf, sont absentes de l'aperçu, en français
- **THEN** les textes sont `1 valeur absente de l'aperçu` et `9 valeurs absentes de l'aperçu`

#### Scenario: Aperçu figé en anglais
- **WHEN** l'annuaire, en anglais, a un aperçu figé
- **THEN** la barre d'état montre `Preview not up to date`

#### Scenario: Source à enregistrer en anglais
- **WHEN** l'annuaire, en anglais, a un aperçu figé par la source modifiée `personnes`
- **THEN** la boîte des raisons donne une phrase en anglais, qui nomme cette source
