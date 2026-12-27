## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.43`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.42"`
- **THEN** la lecture échoue avec une erreur qui cite `0.42` et `0.43`

### Requirement: Contenu prérempli vérifié
La clé facultative `prefill` d'un widget `ContentForm` MUST valoir `ortelia:presentation`, et le champ MUST alors désigner le libellé, l'icône, l'arbre, le formulaire ou la table d'une présentation du modèle `ortelia:app`. Celle d'un widget `ContentTree` MUST valoir `ortelia:menu-bar`, et le champ MUST alors désigner la barre de menus de la fenêtre de ce modèle. Sinon, la vérification échoue avec une erreur située dans le formulaire.

#### Scenario: Section d'une présentation
- **WHEN** l'application de design déclare `prefill` sur les cinq sections d'une présentation
- **THEN** la vérification réussit

#### Scenario: Barre de menus
- **WHEN** l'application de design déclare `"prefill": "ortelia:menu-bar"` sur la barre de la fenêtre
- **THEN** la vérification réussit

#### Scenario: Valeur inconnue
- **WHEN** un champ déclare `"prefill": "ortelia:autre"`
- **THEN** la vérification échoue avec une erreur qui cite `ortelia:autre`

#### Scenario: Valeur d'un autre widget
- **WHEN** un widget `ContentTree` déclare `"prefill": "ortelia:presentation"`
- **THEN** la vérification échoue avec une erreur qui cite cette valeur et `ortelia:menu-bar`

#### Scenario: Autre contenu
- **WHEN** un champ d'une application d'essai, qui montre un autre objet contenu, déclare `"prefill": "ortelia:presentation"`, ou une autre liste `"prefill": "ortelia:menu-bar"`
- **THEN** la vérification échoue avec une erreur qui cite ce champ
