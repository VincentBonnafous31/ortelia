# Spec Delta

## MODIFIED Requirements

### Requirement: Import en erreur
Un import auquel la correspondance donne une erreur de chargement SHALL avoir un problème d'erreur sur sa propriété `model`, dont le message dit l'erreur comme à l'ouverture d'une application : fichier introuvable ou illisible (avec l'erreur du système dans la langue courante), autre version du format, fichier mal formé, nom réservé inconnu, cycle d'imports. Ce problème est une erreur de compilation (voir « La validation l'emporte »).

#### Scenario: Import introuvable dans l'éditeur
- **WHEN** dans une copie de l'éditeur, on crée un import dans le modèle, lui donne pour modèle `absent.model.json` et applique
- **THEN** l'import a un problème d'erreur sur `model`, dont le message dit que le fichier est introuvable, et le champ `Modèle` de son formulaire est encadré

#### Scenario: Fichier importé d'une autre version
- **WHEN** le modèle édité importe `ancien.model.json`, au format `0.8`
- **THEN** l'import a un problème d'erreur sur `model`, qui cite `0.8` et `0.9`
