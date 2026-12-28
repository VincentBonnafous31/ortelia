## ADDED Requirements

### Requirement: Nom du filtre d'une demande de fichier
Le filtre d'une demande de fichier d'un champ SHALL être nommé, dans la langue courante, d'après l'extension en majuscules : `Fichiers JSON` (`JSON files`) pour `json`, `Fichiers PDF` (`PDF files`) pour `pdf`.

#### Scenario: Extension quelconque
- **WHEN** Ortelia est en anglais, et qu'un champ dont le sélecteur a l'extension `pdf` demande un fichier
- **THEN** le filtre de la demande est `PDF files`, d'extension `pdf`
