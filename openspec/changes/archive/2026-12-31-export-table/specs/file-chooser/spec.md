## ADDED Requirements

### Requirement: Demande du fichier d'un export
Une action d'export (voir `table-export`) SHALL émettre une demande de fichier à écrire, de filtre l'extension de son format (`csv`, `json` ou `xml`), dont le nom proposé est l'identifiant de la vue. Elle SHALL partir du dossier du dernier export de la session, sinon de celui de l'application. Une annulation SHALL ne rien écrire.

#### Scenario: Fichier demandé
- **WHEN** on exporte en CSV la vue `personnes` de l'annuaire
- **THEN** la présentation demande un fichier à écrire, nommé `personnes.csv`, de filtre `Fichiers CSV` (`csv`), dans le dossier de l'annuaire

#### Scenario: Dossier du dernier export
- **WHEN** on a exporté dans un autre dossier, puis qu'on exporte de nouveau
- **THEN** la demande part de cet autre dossier

#### Scenario: Demande annulée
- **WHEN** la demande est annulée
- **THEN** aucun fichier n'est écrit, et aucune boîte ne s'ouvre
