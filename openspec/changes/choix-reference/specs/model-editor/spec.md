## MODIFIED Requirements

### Requirement: Formulaire de l'objet sélectionné
L'arbre SHALL envoyer sa sélection sur le canal `selection`, que le formulaire reçoit : le formulaire SHALL montrer l'objet sélectionné seul, dans le formulaire déduit de sa classe réelle. Les champs des références non contenantes (super-classe, type, type de base) sont des listes des cibles possibles (voir `form-editing`).

#### Scenario: Classe sélectionnée
- **WHEN** on clique sur le nœud `Classe : Personne`
- **THEN** le formulaire montre les champs `Nom`, `Abstraite` et `Super-classe`, le champ `Nom` vaut `Personne`, et la liste `Super-classe`, active, est vide

#### Scenario: Référence sélectionnée
- **WHEN** on clique sur le nœud `Référence personnes : Personne`
- **THEN** le formulaire montre les champs de `Feature` puis ceux de `Reference` : `Nom` vaut `personnes`, `Borne supérieure` vaut `*`, et la liste `Type`, active, montre `Classe : Personne`

## ADDED Requirements

### Requirement: Références choisies dans l'éditeur
Dans l'éditeur, la super-classe d'une classe, le type d'un attribut, le type d'une référence et le type de base d'un type de donnée SHALL se choisir dans une liste, sans changer `examples/model-editor/app.json`, et le choix appliqué SHALL être écrit dans le fichier de modèle enregistré.

#### Scenario: Type d'un attribut enregistré
- **WHEN** sur une copie de `examples` dans un dossier temporaire, on sélectionne l'attribut `taille` de `Personne`, choisit `Type de base : Int` dans la liste `Type`, applique, puis enregistre
- **THEN** dans le fichier de modèle enregistré, l'attribut `taille` a `"type": "Int"`, `base-types.json` est inchangé, et le fichier se compile comme un modèle

#### Scenario: Type de base d'un type de donnée
- **WHEN** on sélectionne `Type de donnée : TexteLong`, et que l'on ouvre la liste `Type de base`
- **THEN** elle montre `Type de base : String`, et propose sans entrée vide `Énuméré : SituationFamiliale`, `Type de donnée : TexteLong` puis les six types de base
