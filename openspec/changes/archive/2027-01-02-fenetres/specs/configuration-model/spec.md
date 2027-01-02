# Spec Delta

## MODIFIED Requirements

### Requirement: Noms de la configuration en références
Une clé de `app.json` qui cite par son nom un autre objet de la configuration SHALL être, dans le modèle, une référence non contenante vers la classe de cet objet : un texte (`TextLabel`), une icône, un canal, une action, une source, un jeu de présentations, un sélecteur, un créateur, une fenêtre secondaire ou une langue.

#### Scenario: Références de l'annuaire
- **WHEN** `test-data/annuaire/app.json` est lu comme des données
- **THEN** le titre de la fenêtre désigne l'objet `TextLabel` de clé `annuaire-titre`, l'envoi de la table l'objet canal `personne`, l'icône par défaut de la présentation de `Personne` l'objet icône `personne`, et la langue de chaque texte un objet langue

#### Scenario: Liste de canaux reçus
- **WHEN** le widget de la vue `proprietes` déclare `"receive": ["personne"]`
- **THEN** sa référence multiple `receive` désigne l'objet canal `personne`

#### Scenario: Même nom pour deux genres
- **WHEN** une configuration a un canal `personne` et une icône `personne`
- **THEN** chaque référence désigne l'objet du genre attendu, sans ambiguïté

#### Scenario: Canal inconnu
- **WHEN** une table envoie sur le canal `client`, que la configuration ne déclare pas
- **THEN** la référence est non résolue, garde le nom `client`, et la validation la signale

#### Scenario: Fenêtre d'une action
- **WHEN** une action `OpenWindow` déclare `"window": "fiches"`
- **THEN** sa référence `window` désigne l'objet de `windows` d'identifiant `fiches`
