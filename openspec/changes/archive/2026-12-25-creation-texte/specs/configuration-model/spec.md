# Spec Delta

## MODIFIED Requirements

### Requirement: Noms de la configuration en références
Une clé de `app.json` qui cite par son nom un autre objet de la configuration SHALL être, dans le modèle, une référence non contenante vers la classe de cet objet : un texte (`TextLabel`), une icône, un canal, une action, une source, un jeu de présentations, un sélecteur, un créateur ou une langue.

#### Scenario: Références de l'annuaire
- **WHEN** `examples/annuaire/app.json` est lu comme des données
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

### Requirement: Valeurs par défaut de la configuration
Un attribut du modèle SHALL déclarer pour valeur par défaut celle que le format donne à la clé absente, quand elle est la même dans tous les cas : ordre d'un tri, lecture seule d'une source, niveaux dépliés d'un arbre, bandeau d'un formulaire. Celle de `Application.formatVersion` MUST être la version du format de `app.json` que le système lit.

#### Scenario: Version d'une application neuve
- **WHEN** on compile `ortelia:app`
- **THEN** l'attribut `formatVersion` de `Application` a pour valeur par défaut `0.32`, la version que le système lit

#### Scenario: Clé absente gardée absente
- **WHEN** un critère de tri sans clé `order` est lu comme une donnée, puis écrit
- **THEN** le fichier écrit n'a pas de clé `order` pour ce critère
