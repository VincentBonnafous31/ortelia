# Spec Delta

## ADDED Requirements

### Requirement: Libellés manquants d'un arbre
Au lancement, pour chaque arbre affiché, le libellé de chaque classe concrète dont l'arbre peut montrer des objets, et le libellé de chaque littéral de l'énuméré d'un attribut de libellé de ces classes, SHALL produire un avertissement de libellé manquant s'il manque dans la langue courante, avec les mêmes règles que les autres libellés manquants : une fois par clé, journalisé au niveau `WARN`, et recalculé au changement de langue.

#### Scenario: Libellé de classe manquant
- **WHEN** l'annuaire est ouvert, et que la clé `Annuaire` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `Annuaire` et `fr`, et le nœud de l'annuaire a pour libellé `#Annuaire#`

#### Scenario: Classe que l'arbre ne montre pas
- **WHEN** une vue arbre part de `/annuaire`, qu'aucune autre vue ne montre la racine, et que la clé `Racine` manque en français
- **THEN** il n'y a pas d'avertissement de libellé manquant pour `Racine`

#### Scenario: Littéral d'un attribut de libellé
- **WHEN** la présentation de `Personne` déclare le libellé `situation`, qu'aucune table ni aucun formulaire ne montre la situation, que l'annuaire a une vue arbre, et que la clé `SituationFamiliale.VEUF` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `SituationFamiliale.VEUF` et `fr`
