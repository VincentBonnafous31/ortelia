## MODIFIED Requirements

### Requirement: Valeurs par défaut posées à la création
Un objet créé par l'utilisateur SHALL recevoir la valeur par défaut de chaque attribut de sa classe qui en déclare une, attributs hérités compris : dans la transaction de sa création par une action, ou dans la copie de travail d'un formulaire pour un objet d'un contenu (voir `form-contents`). Ses autres attributs SHALL rester sans valeur. Ces valeurs sont ordinaires : l'utilisateur peut les changer ou les effacer, et elles sont enregistrées dans le fichier de la source.

#### Scenario: Personne créée avec une valeur par défaut
- **WHEN** l'attribut `contact_autorise` de `Personne` déclare `"defaultValue": "true"`, et qu'on déclenche l'action `ajouter-personne`
- **THEN** la nouvelle personne a `contact_autorise` à vrai, ses autres attributs sont sans valeur, la révision du document a augmenté de un, et le formulaire la montre avec la case `Contact` cochée

#### Scenario: Attribut hérité
- **WHEN** une classe `Employe`, qui hérite de `Personne`, est créée par une action, et que `contact_autorise` de `Personne` déclare `"defaultValue": "true"`
- **THEN** le nouvel employé a `contact_autorise` à vrai

#### Scenario: Valeur par défaut enregistrée
- **WHEN** une personne est créée avec `contact_autorise` à vrai par sa valeur par défaut, puis que l'application est enregistrée
- **THEN** le fichier des personnes contient, pour la nouvelle personne, la clé `contact_autorise` de valeur `true`

#### Scenario: Objet ajouté à un contenu
- **WHEN** dans une application d'essai, l'attribut `actif` de la classe `Regle` déclare `"defaultValue": "true"`, et qu'un objet `Regle` est ajouté à un contenu d'un formulaire
- **THEN** la ligne de la nouvelle règle a la case `actif` cochée, et le document n'a pas changé

### Requirement: Version du format d'un modèle neuf
L'attribut `formatVersion` de la classe `Model` du métamodèle SHALL avoir pour valeur par défaut la version du format des fichiers de modèle qu'Ortelia lit. Un modèle créé dans l'éditeur SHALL donc recevoir cette version.

#### Scenario: Valeur par défaut égale à la version lue
- **WHEN** on compile `examples/model-editor/metamodel.model.json`
- **THEN** l'attribut `formatVersion` de `Model` a pour valeur par défaut `0.6`, la version du format des fichiers de modèle qu'Ortelia lit
