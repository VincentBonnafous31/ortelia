## ADDED Requirements

### Requirement: Fichiers d'icônes vérifiés
La vérification de la configuration éditée SHALL lire le fichier de chaque icône déclarée, relatif au dossier de l'application, comme à l'ouverture. Un fichier absent, illisible ou qui n'est pas un SVG valide SHALL être un problème de sévérité erreur sur la propriété du fichier de cette icône, avec le message de l'ouverture, et compter parmi les erreurs qui empêchent l'application de s'ouvrir. Un fichier ajouté ou corrigé SHALL être pris en compte à la modification suivante, un fichier remplacé après « Recharger la configuration ».

#### Scenario: Fichier d'icône absent
- **WHEN** dans une copie de l'annuaire en mode design, on crée une icône `essai` de fichier `icons/essai.svg`, qui n'existe pas, et l'on applique
- **THEN** le champ du fichier de cette icône a une erreur, et Enregistrer ouvre la boîte « Configuration en erreur »

#### Scenario: Fichier qui n'est pas un SVG
- **WHEN** le fichier d'une icône devient `personnes.json` et est appliqué
- **THEN** le champ du fichier de cette icône a une erreur

#### Scenario: Fichier ajouté ensuite
- **WHEN** `icons/essai.svg`, un SVG valide, est créé dans la copie, puis qu'une autre modification est appliquée
- **THEN** l'icône n'a plus d'erreur
