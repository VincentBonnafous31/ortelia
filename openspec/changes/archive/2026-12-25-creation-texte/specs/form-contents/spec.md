# Spec Delta

## MODIFIED Requirements

### Requirement: Contenu en colonnes
Dans un contenu en table, un champ au widget `ContentColumns` SHALL donner une colonne par objet du document que sa référence `by` peut désigner, dans l'ordre du document, d'en-tête le libellé de cet objet. Un objet sans identifiant, ou dont le nom désigne aussi un autre objet, SHALL NOT avoir de colonne. La cellule d'une ligne SHALL montrer l'attribut `value` de l'objet de son contenu qui désigne l'objet de la colonne, et être vide s'il n'y en a pas. Les objets de ce contenu n'ont pas de ligne. La boîte de création (voir `object-creator`) SHALL montrer ces colonnes en champs. Ailleurs, ce contenu SHALL se montrer en lignes, comme sans widget.

#### Scenario: Une colonne par langue
- **WHEN** dans une copie de l'annuaire en mode design, dont le libellé de `Personne.nom` n'a que le texte français, on sélectionne `Libellés`
- **THEN** sa ligne montre `Nom` sous « fr » et une cellule vide sous « en »

#### Scenario: Colonnes du document
- **WHEN** l'on ajoute une langue `es` sans appliquer
- **THEN** la table des libellés n'a pas encore de colonne « es »

#### Scenario: Langue sans code
- **WHEN** l'on vide le code de la langue `en`, puis applique
- **THEN** la table des libellés n'a plus de colonne anglaise, et la langue est signalée sans code

#### Scenario: Code en double
- **WHEN** l'on ajoute une seconde langue `fr`, puis applique, et que l'on corrige ensuite son code en `es`
- **THEN** la table n'a pas de colonne « fr » tant que le code est en double, puis elle la montre à nouveau avec tous ses textes
