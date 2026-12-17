## ADDED Requirements

### Requirement: Classes homonymes dans le modèle édité
Dans l'éditeur de modèles, deux packages SHALL pouvoir déclarer chacun une classe de même nom. Les références vers chacune SHALL se choisir dans les listes et les boîtes de choix, se montrer par la forme écrite de leur nom (voir `qualified-names`) et s'enregistrer sans ambiguïté, et le modèle enregistré SHALL se compiler.

#### Scenario: Deux classes Personne
- **WHEN** sur une copie de `examples`, on crée dans le modèle un package `rh` avec une classe `Personne`, on choisit pour une référence de `rh.Personne` le type `Personne` de `rh` dans la liste, applique, puis enregistre
- **THEN** la validation ne donne aucun problème, le libellé de la référence montre `rh.Personne`, celui de `personnes` d'`Annuaire` montre `annuaire.Personne`, et le fichier enregistré se compile comme un modèle
