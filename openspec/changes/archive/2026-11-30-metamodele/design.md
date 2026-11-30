# Conception : métamodèle décrit avec lui-même

## Context

Voir `proposal.md` pour les raisons. L'état du code qui commande l'approche :

- `ortelia-model` lit les fichiers de modèle par des types serde (`metamodel/file.rs` : `ModelFile`, `PackageDef`, `ClassDef`, `AttributeDef`, `ReferenceDef`, `EnumDef`, `DataTypeDef`, `ConstraintDef`), tous en `deny_unknown_fields`, puis les compile (`metamodel/compile.rs`). La version attendue est `MODEL_FORMAT_VERSION` (`metamodel/mod.rs`). Le compilateur ignore déjà `constraints`, `defaultValue`, `refersTo`, `identifier` et les restrictions des types de données ; il refuse les attributs multivalués (`ModelError::MultiValuedAttribute`).
- `ortelia-config` lit `app.json` par `AppFile`, avec un champ `$schema` facultatif ; la version attendue est `APP_FORMAT_VERSION`, `0.9`.
- Les schémas JSON (`schemas/*.schema.json`) sont générés par `cargo xtask gen-schemas` depuis ces types (feature `json-schema`, schemars 1.2.3, réservé à `xtask`) ; ils rangent leurs définitions sous `definitions` et y renvoient par `$ref`.
- Le lecteur JSON de données (`ortelia-service`) refuse toute clé qui n'est ni `_type_` ni un attribut ou une référence de la classe ; l'écriture (`AppContext::write_source`, utilisée par l'enregistrement) écrit chaque objet dans l'ordre du modèle, attributs hérités d'abord, et n'écrit pas une valeur absente. Le lecteur n'applique aucune valeur par défaut.
- Les clés employées par les trois fichiers de modèle des exemples sont toutes décrites par le métamodèle, sauf `$schema` ; le seul refus de compilation du métamodèle est `Enum.literals`.

## Goals / Non-Goals

**Goals :**
- Un format 0.2 des fichiers de modèle et un métamodèle qui le décrit clé pour clé, vérifiés l'un contre l'autre par un test qui échoue dès qu'ils divergent.
- La preuve, par des tests de `ortelia-service`, que les trois exemples font l'aller-retour lecture, écriture, relecture comme données du métamodèle.

**Non-Goals :**
- Comparer les types des valeurs entre le schéma et le métamodèle (un `Identifier` contre un texte, un énuméré contre une liste de chaînes) : le test de garde compare les clés, leur caractère obligatoire et les listes. Les types viendront avec la vérification des références (incrément 10) si le besoin apparaît.
- Rendre la mise en page des fichiers réécrits plus proche de l'écriture à la main.

## Decisions

### D1. Format 0.2 : changements dans les types serde (`ortelia-model`)

- `EnumDef { name, literals: Vec<LiteralDef> }`, avec `LiteralDef { name: String }` ; plus de `base_type`. Le compilateur reprend les noms des littéraux (`literals.iter().map(|l| &l.name)`) : `EnumType` garde sa liste de noms, rien ne change au-delà de la lecture du fichier (Store, présentation, libellés).
- `ConstraintDef.severity: Option<Severity>`, avec `enum Severity { Error, Warning, Info }` en `#[serde(rename_all = "UPPERCASE")]` : serde refuse toute autre valeur (« unknown variant »), une phrase que `JsonError` reconnaît déjà, donc un message traduit sans travail de plus.
- `ModelFile` perd son champ `schema` : `$schema` devient une clé inconnue, refusée par `deny_unknown_fields`.
- Les listes d'un fichier de modèle sont toutes facultatives (`#[serde(default)]`), `literals` compris, qui était obligatoire. Une seule règle pour le test de garde (une liste n'est jamais une clé obligatoire, comme une référence multiple de borne inférieure 0), et `"literals": []` était déjà admis.
- `MODEL_FORMAT_VERSION` passe à `"0.2"`. Pas de migration : le dépôt est le seul utilisateur des fichiers 0.1.

Alternative écartée : accepter les deux formes de littéraux (texte ou objet, `#[serde(untagged)]`). Le format ne serait plus décrit par le métamodèle, et un fichier écrit à la main en ancienne forme ne se lirait pas comme données.

### D2. `app.json` 0.10 (`ortelia-config`)

`AppFile` perd son champ `schema`, `APP_FORMAT_VERSION` passe à `"0.10"`. La version reste comparée comme un texte : `0.10` n'a pas à être plus grand que `0.9`.

### D3. Le métamodèle réécrit

`examples/model-editor/metamodel.model.json` suit la structure retenue :

```
Model        { formatVersion [1] ; packages: Package[*] }
Package      { name [1] ; packages: Package[*], classes: Class[*],
                          enums: Enum[*], dataTypes: DataType[*] }
Class        { name [1], superClass -> Class, abstract ;
               attributes: Attribute[*], references: Reference[*],
               constraints: Constraint[*] }
Feature      (abstraite) { name [1], lowerBound = 0, upperBound = 1 }
  Attribute  { type [1] -> Type, defaultValue, unit, identifier, refersTo -> Class }
  Reference  { type [1] -> Class }
Type         (abstraite) { name [1] }
  DataType   { baseType [1] -> Type, pattern, min, max, minLength, maxLength }
  Enum       { literals: EnumLiteral[*] }
EnumLiteral  { name [1] }
Constraint   { name [1], severity: Severity = ERROR, expression [1], message }
```

Les références par nom (`superClass`, `type`, `baseType`, `refersTo`) restent des attributs de type `Identifier` avec `refersTo` : leur vérification est l'incrément 10. Le métamodèle porte lui-même au format 0.2 ses littéraux (`Severity`) et sa contrainte de bornes.

Les noms des clés du format sont en anglais (`superClass`, `lowerBound`…) : le métamodèle les reprend tels quels, puisque la correspondance entre fichier et modèle est l'identité. Le lecteur range les références par nom de classe : `Model` ne crée pas de conflit avec le type Rust `Model`, ce sont deux espaces de noms distincts.

### D4. Test de garde (`ortelia-model`, test d'intégration)

Un test lit `schemas/model.schema.json` (chemin par `CARGO_MANIFEST_DIR`, comme les autres tests qui lisent `examples/`) en `serde_json::Value`, compile le métamodèle, puis compare, pour chaque paire de la table :

| Définition du schéma | Classe du métamodèle |
|---|---|
| racine du schéma (`ModelFile`) | `Model` |
| `PackageDef` | `Package` |
| `ClassDef` | `Class` |
| `AttributeDef` | `Attribute` |
| `ReferenceDef` | `Reference` |
| `DataTypeDef` | `DataType` |
| `EnumDef` | `Enum` |
| `LiteralDef` | `EnumLiteral` |
| `ConstraintDef` | `Constraint` |

- les clés de `properties` et les noms des attributs et références de la classe, hérités compris, sont les mêmes ensembles ;
- une clé est dans `required` si et seulement si son attribut a une borne inférieure de 1 ;
- une clé dont le schéma est un tableau (`"type": "array"`, éventuellement `["array", "null"]`) correspond à une référence de borne supérieure -1, et réciproquement.

Toute définition du schéma absente de la table fait aussi échouer le test : un nouveau type serde ne passe pas inaperçu. Les messages citent la clé et la classe (scénarios de `config-schemas`). La comparaison est écrite comme une fonction de deux arguments (schéma, modèle) : les scénarios d'échec se testent sur un schéma modifié en mémoire.

Pourquoi le schéma versionné plutôt que schemars dans le test : schemars n'est compilé que pour `xtask` (feature `json-schema`), et `gen-schemas --check` garantit déjà que le fichier versionné correspond aux types serde. Alternative écartée : un test dans `xtask`, qui aurait schemars sous la main, mais `xtask` n'a pas de tests de cette sorte et le métamodèle est l'affaire de `ortelia-model`.

### D5. Aller-retour des trois exemples (`ortelia-service`, tests)

Pour chaque fichier (`annuaire.model.json`, `reseau.model.json`, `metamodel.model.json`), dans un dossier temporaire (`tempfile`, déjà employé) :

1. copier le métamodèle et le fichier, et écrire un `app.json` minimal : modèle le métamodèle, racine `Model`, une source `json` de cible `/` sur la copie, `languages` `["en"]`, une fenêtre d'une vue vide ;
2. `AppContext::open`, sans erreur ni diagnostic ;
3. `write_source(0, réécrit)`, puis rouvrir sur le fichier réécrit et `write_source(0, réécrit2)` ;
4. comparer les fichiers par serde : `ModelFile` de l'original et du réécrit égaux (les types `*Def` reçoivent `PartialEq`), et le réécrit se compile ;
5. comparer `réécrit` et `réécrit2` octet pour octet.

L'égalité des `ModelFile` dit à la fois « mêmes objets, mêmes valeurs, même ordre » (toute perte à la lecture ou à l'écriture changerait une valeur ou une liste) et « même modèle compilé » (la compilation est déterministe) : pas besoin de comparer deux Stores objet par objet, ni de donner `PartialEq` à `Model`, qui contient des index et des tables de noms. L'égalité des octets de la seconde écriture dit que l'écriture est stable.

Le scénario « Modèle de l'annuaire en données » parcourt en plus le Store ouvert (racine `Model`, package, classes, littéraux en objets `EnumLiteral`).

### D6. Association des schémas dans l'éditeur

`.vscode/settings.json`, versionné :

```json
{
  "json.schemas": [
    { "fileMatch": ["app.json"], "url": "./schemas/app.schema.json" },
    { "fileMatch": ["*.model.json"], "url": "./schemas/model.schema.json" }
  ]
}
```

`.vscode/` n'est pas ignoré par git. Un test (`xtask` ou `ortelia-config`) vérifie qu'aucun `app.json` ni `*.model.json` de `examples/` ne contient `$schema` et que le réglage associe bien les deux motifs à des fichiers qui existent (scénarios de `config-schemas`).

### D7. Documents

- `docs/architecture-couches.md` : une section 15, « Le métamodèle décrit avec lui-même », avec deux décisions :
  - D43 : littéraux en objets, métamodèle exact, garde par le schéma ;
  - D44 : pas de `$schema` dans les fichiers, validation à l'ouverture, association des schémas par le nom dans l'éditeur.
- `CLAUDE.md` : section « JSON Schema des fichiers de configuration » (plus de `$schema`, association par `.vscode/settings.json`, test de garde), lignes des exemples et des schémas, état du projet.
- `docs/feuille-de-route.md` : incrément 7 marqué fait à la fin.

## Risks / Trade-offs

- [Les fichiers de modèle écrits à la main deviennent plus verbeux : `{ "name": "MARIE" }`] → assumé (choix B) ; l'éditeur de modèles les écrira à terme.
- [L'enregistrement d'un fichier de modèle change sa mise en page et l'ordre de ses clés (`name, lowerBound, upperBound, type`)] → assumé, comme pour les données ; les exemples restent écrits à la main, et rien n'enregistre encore un fichier de modèle hors des tests.
- [Le test de garde dépend de la forme des schémas générés par schemars (`definitions`, `$ref`, `anyOf` avec `null`)] → la lecture du schéma reste locale au test ; une montée de version de schemars qui changerait cette forme ferait échouer le test, pas le produit, et `gen-schemas --check` signalerait aussi le changement.
- [Retirer `$schema` prive de l'aide de l'éditeur un `app.json` hors du dépôt] → les applications déployées seront éditées par le mode design ; d'ici là, un utilisateur peut associer les schémas dans les réglages de son éditeur.

## Migration Plan

Pas de migration automatique : les fichiers 0.1 et les `app.json` 0.9 du dépôt (exemples, fichiers écrits par les tests, copies de `gen-data`) sont réécrits dans le même changement. Une copie locale d'une ancienne version (`tools/sandbox/app`, dossiers de `gen-data`) est refusée avec un message qui cite la version lue et la version attendue ; on la régénère.
