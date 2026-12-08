## MODIFIED Requirements

### Requirement: Marque d'erreur d'un nœud
Chaque ligne de l'arbre SHALL indiquer la sévérité la plus grave (`ERROR`, puis `WARNING`, puis `INFO`) des problèmes de validation de son objet et de ses descendants dans le document, que ses nœuds soient dépliés ou repliés. Une ligne sans problème dans sa branche n'a pas de marque. L'indication SHALL suivre la révision courante du document.

#### Scenario: Classe au nom invalide
- **WHEN** dans l'éditeur de modèles, on renomme la classe `Personne` en `2Personne` et applique
- **THEN** les lignes de la classe, du package `annuaire`, du modèle et de l'espace de travail ont la marque d'erreur, et les lignes de la classe `Annuaire` et des types de base ne l'ont pas

#### Scenario: Descendant caché par un nœud replié
- **WHEN** ensuite on replie le package `annuaire`
- **THEN** la ligne du package a toujours la marque d'erreur

#### Scenario: Erreur corrigée
- **WHEN** ensuite on renomme la classe en `Personne` et applique
- **THEN** plus aucune ligne n'a la marque d'erreur

#### Scenario: Avertissement
- **WHEN** dans l'éditeur, on coche `identifier` de l'attribut `prenom` de `Personne`, qui n'a pas de borne inférieure, et applique
- **THEN** les lignes de l'attribut, de la classe, du package, du modèle et de l'espace de travail ont la marque d'avertissement

#### Scenario: La plus grave l'emporte
- **WHEN** ensuite on renomme la classe `Personne` en `2Personne` et applique
- **THEN** la ligne de l'attribut a la marque d'avertissement, et celles de la classe, du package, du modèle et de l'espace de travail la marque d'erreur

### Requirement: Affichage de la marque d'erreur
L'interface SHALL peindre la marque de la sévérité de la ligne, une icône propre à Ortelia incluse dans l'exécutable (erreur, avertissement ou information), dans le coin bas gauche de l'icône de la ligne, par-dessus les décorations de la présentation. Une ligne sans icône ni décoration n'a pas de marque. L'interface SHALL NOT calculer quelles lignes ont une marque, ni laquelle.

#### Scenario: Marque peinte
- **WHEN** dans un test sans écran de l'application egui complète de `examples/model-editor`, la classe `Personne` est renommée `2Personne` et appliquée
- **THEN** la texture de la marque d'erreur est chargée, et l'arbre est dessiné sans erreur

#### Scenario: Marque d'avertissement peinte
- **WHEN** dans un test sans écran de l'application egui complète de `examples/model-editor`, l'attribut `prenom` de `Personne`, sans borne inférieure, devient un identifiant
- **THEN** la texture de la marque d'avertissement est chargée, et celle de la marque d'erreur ne l'est pas
