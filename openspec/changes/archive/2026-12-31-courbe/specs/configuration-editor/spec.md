## ADDED Requirements

### Requirement: Courbe dans l'application de design
La fiche d'un widget `Chart` SHALL montrer ses données et ses canaux dans un onglet, ses séries et ses lacunes dans un autre, où l'on en ajoute et en retire. Renommer dans le modèle édité un attribut qu'une série ou une lacune désigne SHALL le changer aussi dans la configuration.

#### Scenario: Attribut renommé
- **WHEN** l'on renomme l'attribut `valeur` de `Releve` en `mesure`
- **THEN** la série a `y` valant `mesure`, et la configuration est sans erreur

#### Scenario: Lacune ajoutée
- **WHEN** l'on ajoute une lacune à une courbe, qu'on choisit sa classe `Lacune`, son début `instant` et sa fin `fin`
- **THEN** la configuration est sans erreur, et la fenêtre principale montre les bandes

### Requirement: Chemins d'une courbe choisis
Les données d'une courbe SHALL avoir un bouton de choix, comme celles d'une table (voir « Chemins de la configuration choisis »), mais dont la boîte ne traverse pas de liste. L'axe et la valeur d'une série, le début et la fin d'une lacune SHALL avoir un bouton de choix, dont la boîte ne rend choisissables que les attributs de leur classe, hérités compris.

#### Scenario: Valeur d'une série
- **WHEN** l'on ouvre la boîte de `y` d'une série de classe `Releve`
- **THEN** `valeur` et `instant`, hérité de `Mesure`, y sont choisissables

#### Scenario: Données d'une courbe
- **WHEN** une courbe déclare `"from": "Capteur"`, et que l'on ouvre la boîte de ses données
- **THEN** `mesures` y est choisissable, et ses propres listes n'y sont pas
