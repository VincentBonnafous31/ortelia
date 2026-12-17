## MODIFIED Requirements

### Requirement: Affichage de la marque d'erreur
L'interface SHALL peindre la marque de la sévérité de la ligne, une icône propre à Ortelia incluse dans l'exécutable (erreur, avertissement ou information), dans le coin bas gauche de l'icône de la ligne, par-dessus les décorations de la présentation. Une ligne sans icône ni décoration n'a pas de marque. L'interface SHALL NOT calculer quelles lignes ont une marque, ni laquelle.

#### Scenario: Marque peinte
- **WHEN** dans un test sans écran de l'application egui complète de l'éditeur de modèles, la classe `Personne` est renommée `2Personne` et appliquée
- **THEN** la texture de la marque d'erreur est chargée, et l'arbre est dessiné sans erreur

#### Scenario: Marque d'avertissement peinte
- **WHEN** dans un test sans écran de l'application egui complète de l'éditeur de modèles, l'attribut `prenom` de `Personne`, sans borne inférieure, devient un identifiant
- **THEN** la texture de la marque d'avertissement est chargée, et celle de la marque d'erreur ne l'est pas
