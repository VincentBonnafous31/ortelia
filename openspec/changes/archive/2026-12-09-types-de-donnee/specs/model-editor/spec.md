## MODIFIED Requirements

### Requirement: Types de base de l'éditeur
L'éditeur SHALL fournir les types de base `String`, `Int`, `Float`, `Boolean`, `Date` et `DateTime` comme des objets de la classe `BaseType` du métamodèle, dans cet ordre, lus de `examples/model-editor/base-types.json` par la source en lecture seule `types-de-base`. Le type d'un attribut désigne ainsi un type de base, un type de donnée ou un énuméré du modèle ; le type de base d'un type de donnée, un type de base seulement.

#### Scenario: Types de base dans l'arbre
- **WHEN** on ouvre `examples/model-editor`
- **THEN** sous le nœud `Types de base`, l'arbre montre `Type de base : String`, `Type de base : Int`, `Type de base : Float`, `Type de base : Boolean`, `Type de base : Date` et `Type de base : DateTime`, chacun avec l'icône `type-de-base`

#### Scenario: Type d'un attribut
- **WHEN** on ouvre `examples/model-editor`, et que l'on lit la référence `type` de l'attribut `taille` de `Personne`
- **THEN** elle désigne le type de base `Float`

#### Scenario: Type de base d'un type de donnée écrit à la main
- **WHEN** on ouvre une copie de `examples` où le type de donnée `TexteLong` de `annuaire.model.json` a pour type de base l'énuméré `SituationFamiliale`
- **THEN** l'éditeur s'ouvre, et la validation donne un problème de référence non résolue sur la référence `baseType` de `TexteLong`

### Requirement: Références choisies dans l'éditeur
Dans l'éditeur, la super-classe d'une classe, le type d'un attribut, le type d'une référence et le type de base d'un type de donnée SHALL se choisir dans une liste, sans changer `examples/model-editor/app.json`, et le choix appliqué SHALL être écrit dans le fichier de modèle enregistré. La liste du type de base d'un type de donnée SHALL ne proposer que les types de base.

#### Scenario: Type d'un attribut enregistré
- **WHEN** sur une copie de `examples` dans un dossier temporaire, on sélectionne l'attribut `taille` de `Personne`, choisit `Type de base : Int` dans la liste `Type`, applique, puis enregistre
- **THEN** dans le fichier de modèle enregistré, l'attribut `taille` a `"type": "Int"`, `base-types.json` est inchangé, et le fichier se compile comme un modèle

#### Scenario: Type de base d'un type de donnée
- **WHEN** on sélectionne `Type de donnée : TexteLong`, et que l'on ouvre la liste `Type de base`
- **THEN** elle montre `Type de base : String`, et propose sans entrée vide les six types de base seulement, de `Type de base : String` à `Type de base : DateTime`, sans énuméré ni type de donnée

### Requirement: Modèle construit de zéro
Dans l'éditeur, un modèle commencé par Nouveau modèle, complété par les actions de création et le formulaire, puis enregistré par Enregistrer sous…, SHALL donner un fichier de modèle que l'application qui le cite lit tel quel.

#### Scenario: Modèle de l'annuaire réenregistré
- **WHEN** dans une copie de `examples`, l'éditeur ouvre par Ouvrir un modèle… `annuaire/annuaire.model.json`, puis l'enregistre par Enregistrer sous… dans `annuaire/copie.model.json`, et que l'annuaire de la copie cite ce fichier au lieu de `annuaire.model.json`
- **THEN** l'annuaire s'ouvre sans erreur, avec ses dix personnes

#### Scenario: Modèle neuf enregistré
- **WHEN** dans l'éditeur, on choisit Nouveau modèle, crée un package `essai` puis une classe `Chose` concrète, nomme les deux, puis Enregistrer sous… dans un dossier temporaire
- **THEN** le fichier écrit se compile comme modèle, avec le format `0.5`, le package `essai` et la classe `Chose`
