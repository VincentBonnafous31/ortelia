## MODIFIED Requirements

### Requirement: Forme du fichier JSON écrit
Une source de format `json` SHALL être écrite avec la correspondance identité, comme elle est lue : la valeur du fichier est ce que porte la branche de la source (un tableau d'objets pour une liste, un objet pour une référence simple), et chaque objet a une clé par attribut ou par référence de sa classe, de contenance ou non. Une référence non contenante s'écrit par l'identifiant de sa cible (voir `object-references`). Le fichier SHALL être indenté de deux espaces, avec une clé par ligne, terminé par un saut de ligne, et les textes écrits en UTF-8, sans échappement des caractères non ASCII.

#### Scenario: Texte accentué
- **WHEN** une source contient le texte `Référente`
- **THEN** le fichier écrit contient `Référente` tel quel, sans séquence `\u`

#### Scenario: Super-classe écrite
- **WHEN** une copie de `crates/ortelia-model/builtin/metamodel.model.json` est ouverte comme données du métamodèle, puis écrite
- **THEN** la classe `Attribute` a `"superClass": "Feature"`, après la clé `name` et avant la clé `attributes`

### Requirement: Enregistrer une source sans emplacement
L'intention Enregistrer SHALL demander un fichier où enregistrer (voir `file-chooser`) pour chaque source modifiée qui n'a pas d'emplacement, l'une après l'autre dans l'ordre de `sources`, après avoir écrit les sources modifiées qui en ont un. Le fichier choisi est écrit et devient l'emplacement de la source, comme par `SaveSourceAs` (voir `data-sources`). Une annulation SHALL arrêter les demandes restantes ; les sources déjà écrites le restent.

#### Scenario: Nouveau modèle enregistré
- **WHEN** dans l'éditeur d'essai, on choisit Nouveau modèle, qu'un package y est créé, puis qu'on tape Ctrl+S et que la boîte rend `annuaire.model.json` dans un dossier temporaire
- **THEN** ce fichier contient le modèle, la source `modele` a ce fichier pour emplacement, et l'éditeur d'essai n'a plus de modification non enregistrée

#### Scenario: Demande annulée
- **WHEN** même situation, et que la boîte est annulée
- **THEN** rien n'est écrit, et l'éditeur d'essai a toujours des modifications non enregistrées
