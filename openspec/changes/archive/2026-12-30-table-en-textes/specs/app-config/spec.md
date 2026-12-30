## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.58`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.57"`
- **THEN** la lecture échoue avec une erreur qui cite `0.57` et `0.58`

### Requirement: Contenu et fiche vérifiés
Le widget `ContentWithForm` MUST avoir une clé `viewer`, un widget `ContentTable` ou `ContentTree`, vérifié comme s'il était celui du champ, et SHALL avoir une clé facultative `side`, `below` (par défaut) ou `right`, la place de la fiche, et une clé facultative `editInTable`, `false` par défaut, qui rend les cellules de la table modifiables sur place. Avec un arbre, `editInTable` SHALL être sans effet.

#### Scenario: Table et fiche
- **WHEN** le champ `personnes` d'`Annuaire` a pour widget `{ "_type_": "ContentWithForm", "viewer": { "_type_": "ContentTable" }, "side": "right" }`
- **THEN** la vérification réussit

#### Scenario: Autre widget dans `viewer`
- **WHEN** `viewer` a pour `_type_` `ContentForm`
- **THEN** la lecture échoue avec une erreur qui cite `ContentForm`

#### Scenario: Référence simple
- **WHEN** un tel champ, avec un arbre, désigne la référence simple `annuaire` de `Racine`
- **THEN** la vérification échoue avec une erreur qui cite `annuaire`

#### Scenario: Erreur dans `viewer`
- **WHEN** la table de `viewer` déclare un `rowPer` inconnu
- **THEN** l'erreur est située à `….widget.viewer`, clé `rowPer`

#### Scenario: Table modifiable sur place
- **WHEN** ce widget, avec une table, déclare `"editInTable": true`
- **THEN** la vérification réussit

#### Scenario: Arbre modifiable sur place
- **WHEN** ce widget, avec un arbre, déclare `"editInTable": true`
- **THEN** la vérification réussit, et le champ montre l'arbre comme sans cette clé
