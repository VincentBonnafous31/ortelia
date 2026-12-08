## ADDED Requirements

### Requirement: Enregistrer une source sans emplacement
L'intention Enregistrer SHALL demander un fichier où enregistrer (voir `file-chooser`) pour chaque source modifiée qui n'a pas d'emplacement, l'une après l'autre dans l'ordre de `sources`, après avoir écrit les sources modifiées qui en ont un. Le fichier choisi est écrit et devient l'emplacement de la source, comme par `SaveSourceAs` (voir `data-sources`). Une annulation SHALL arrêter les demandes restantes ; les sources déjà écrites le restent.

#### Scenario: Nouveau modèle enregistré
- **WHEN** dans l'éditeur, on choisit Nouveau modèle, qu'un package y est créé, puis qu'on tape Ctrl+S et que la boîte rend `annuaire.model.json` dans un dossier temporaire
- **THEN** ce fichier contient le modèle, la source `modele` a ce fichier pour emplacement, et l'éditeur n'a plus de modification non enregistrée

#### Scenario: Demande annulée
- **WHEN** même situation, et que la boîte est annulée
- **THEN** rien n'est écrit, et l'éditeur a toujours des modifications non enregistrées

### Requirement: Échecs rassemblés après les demandes
Les erreurs d'écriture d'un même Enregistrer, demandes de fichier comprises, SHALL être montrées ensemble dans la boîte « Enregistrement impossible », une fois toutes les écritures faites ou les demandes arrêtées.

#### Scenario: Échec puis demande
- **WHEN** une application a une source modifiée dont le dossier est en lecture seule et une source modifiée sans emplacement, qu'on enregistre et que la boîte rend un fichier inscriptible
- **THEN** la seconde source est écrite, puis la boîte « Enregistrement impossible » montre l'erreur de la première
