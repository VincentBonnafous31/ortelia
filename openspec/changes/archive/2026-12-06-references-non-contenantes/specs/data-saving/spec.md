## MODIFIED Requirements

### Requirement: Forme du fichier JSON écrit
Une source de format `json` SHALL être écrite avec la correspondance identité, comme elle est lue : la valeur du fichier est ce que porte la branche de la source (un tableau d'objets pour une liste, un objet pour une référence simple), et chaque objet a une clé par attribut ou par référence de sa classe, de contenance ou non. Une référence non contenante s'écrit par l'identifiant de sa cible (voir `object-references`). Le fichier SHALL être indenté de deux espaces, avec une clé par ligne, terminé par un saut de ligne, et les textes écrits en UTF-8, sans échappement des caractères non ASCII.

#### Scenario: Texte accentué
- **WHEN** une source contient le texte `Référente`
- **THEN** le fichier écrit contient `Référente` tel quel, sans séquence `\u`

#### Scenario: Super-classe écrite
- **WHEN** une copie de `examples/model-editor/metamodel.model.json` est ouverte comme données du métamodèle, puis écrite
- **THEN** la classe `Attribute` a `"superClass": "Feature"`, après la clé `name` et avant la clé `attributes`
