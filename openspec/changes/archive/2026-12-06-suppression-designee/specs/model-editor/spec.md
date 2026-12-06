## ADDED Requirements

### Requirement: Suppression d'un objet utilisé dans l'éditeur
Dans l'éditeur, supprimer un objet désigné par d'autres (une classe, un énuméré, un type de donnée) SHALL ouvrir une boîte qui nomme les références qui le désignent et laisse le choix entre les vider, les garder non résolues avec leur identifiant, ou annuler, sans changer `examples/model-editor/app.json`. Le choix appliqué SHALL être écrit dans le fichier de modèle enregistré.

#### Scenario: Classe `Personne` supprimée en vidant les références
- **WHEN** sur une copie de `examples` dans un dossier temporaire, on sélectionne `Classe : Personne` dans l'arbre, déclenche l'action de suppression, choisit `Supprimer et vider les références`, puis enregistre
- **THEN** le nœud de la référence d'`Annuaire` n'a plus de type dans son libellé, et dans le fichier de modèle enregistré, la classe `Personne` est absente et la référence `personnes` d'`Annuaire` n'a pas de clé `type`

#### Scenario: Énuméré supprimé en gardant les identifiants
- **WHEN** sur une copie de `examples`, on supprime l'énuméré `SituationFamiliale` en choisissant `Supprimer et garder les identifiants`, puis enregistre
- **THEN** dans le fichier de modèle enregistré, l'énuméré est absent et l'attribut `situation` de `Personne` a toujours `"type": "SituationFamiliale"`
