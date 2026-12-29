## MODIFIED Requirements

### Requirement: Objet reçu montré en ligne d'un contenu
Un objet reçu par un formulaire, montré comme ligne d'un champ de contenu, comme nœud d'un contenu en arbre, ou par le formulaire d'un contenu, dans le formulaire de l'un de ses ancêtres (voir `form-contents`), quel que soit l'onglet courant, SHALL être remplacé par le plus proche de ces ancêtres, puis la même règle s'applique à cet ancêtre. Le formulaire de l'ancêtre est celui que la vue montrerait pour lui. Un ancêtre qui ne montre pas l'objet reçu, comme celui dont une table sans fiche ne montre que la ligne qui porte cet objet, SHALL être passé. Un objet qui n'est montré en ligne par aucun ancêtre est montré lui-même.

#### Scenario: Condition montrée par sa contrainte
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, et que la vue `proprietes` reçoit un événement `Select` d'une `Comparaison` de la condition de la contrainte `bornes`, à la profondeur 1
- **THEN** le formulaire montre la contrainte `bornes`, et son champ `Condition` a la ligne de cette `Comparaison`

#### Scenario: Objet qui n'est pas montré en ligne
- **WHEN** dans l'éditeur, la vue `proprietes` reçoit un événement `Select` de l'attribut `nom` de `Personne`
- **THEN** le formulaire montre l'attribut `nom`

#### Scenario: Colonne montrée par sa présentation
- **WHEN** l'annuaire est en mode design, et que la vue `proprietes` reçoit un événement `Select` de la troisième colonne de la table de `Personne`
- **THEN** le formulaire montre la présentation de `Personne`, et la troisième ligne de ses colonnes est sélectionnée

#### Scenario: Objet porté par la ligne d'une table seule
- **WHEN** dans une application d'essai, le formulaire de la racine montre des notes par le widget `ContentTable`, et reçoit un détail de la deuxième note
- **THEN** il montre ce détail ; par le widget `ContentWithForm`, il montrerait la racine, la deuxième ligne sélectionnée
