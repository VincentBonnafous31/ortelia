# Proposition : comparaisons typées

## Why

Dans l'éditeur de modèles, la valeur d'une comparaison se saisit toujours comme un texte libre, et la liste des opérateurs propose les six opérateurs quel que soit l'attribut comparé : rien ne guide l'utilisateur vers une date bien écrite ou le nom exact d'un littéral, et une erreur ne se voit qu'à l'ouverture de l'application. Les conditions n'ont pas non plus d'opérateur de texte (contient, commence par), ni d'appartenance à une liste de valeurs, qu'on écrit aujourd'hui par un `Or` de comparaisons. C'est le deuxième changement de l'incrément 15 de l'application 3 (`docs/feuille-de-route-annuaire-design.md`, « Le modèle compris pendant l'édition ») : il s'appuie sur le modèle partiel de l'analyse, que donne `compilation-tolerante`, pour connaître le type de l'attribut qu'une comparaison désigne.

## What Changes

- **Opérateurs de texte** : `CONTAINS` (contient) et `STARTS_WITH` (commence par), sensibles à la casse, pour `Compare` et `CompareAttributes` sur un texte.
- **Nouvelle condition `In`** : `{ "_type_": "In", "path": …, "values": [{ "value": … }, …] }`, vraie si l'attribut désigné a l'une des valeurs ; pour un texte, un entier, une date ou un énuméré. `Compare` garde sa valeur unique.
- **Opérateurs selon le type**, vérifiés à la compilation d'un modèle et à l'ouverture de `app.json` : texte `=`, `≠`, contient, commence par ; entier, décimal, date, date-heure les six opérateurs d'égalité et d'ordre ; booléen `=` seulement ; énuméré `=` et `≠`. **BREAKING** : `≠` sur un booléen est désormais refusé (aucune condition des exemples ne l'emploie ; on écrit `Not` d'un `=`).
- **BREAKING** Formats : les fichiers de modèle passent au format 0.7, `app.json` au format 0.22. Les exemples, la valeur par défaut de `Model.formatVersion` et les fichiers des tests suivent.
- **Métamodèle** : classes `In` (sous-classe de `Condition`) et `InValue` (attribut obligatoire `value`), littéraux `CONTAINS` et `STARTS_WITH` de `CompareOp` ; les contraintes `facetteMin` et `facetteMax` s'écrivent avec `In` (`baseType.name` parmi `Int`, `Float`).
- **Chemin résolu depuis une classe** : `ortelia-model` donne l'attribut et le type que désigne le chemin d'une condition depuis une classe.
- **Éditeur, ligne d'une comparaison** : la valeur se saisit selon le type de l'attribut désigné par le chemin, résolu depuis la classe de la contrainte dans le modèle de l'analyse (texte, nombre, date avec calendrier, date-heure, liste vrai / faux, liste des littéraux) ; la liste des opérateurs ne propose que ceux du type ; un chemin changé remet l'opérateur à `=` s'il ne convient plus, et garde la valeur. Chemin non résolu : texte libre et six opérateurs, comme aujourd'hui.
- **Éditeur, ligne d'une valeur parmi** (`In`) : sur un énuméré, une case à cocher par littéral ; sinon une ligne par valeur, saisie selon le type, avec `+`.
- **Éditeur, comparaison d'attributs** : la boîte de choix du second attribut ne propose que les attributs du type du premier.
- Ces comportements sont ceux des classes de condition du métamodèle intégré, reconnues par leur identité (comme un modèle, voir `compilation-tolerante`) : aucune déclaration n'est ajoutée à `app.json` pour les activer.

## Capabilities

### New Capabilities

- `typed-comparisons` : édition typée des conditions du métamodèle intégré dans un formulaire : classe de contexte d'une condition, valeur selon le type, opérateurs selon le type, remise de l'opérateur, cases des littéraux d'un `In`, second attribut d'une comparaison d'attributs filtré par type.

### Modified Capabilities

- `conditions` : opérateurs `CONTAINS` et `STARTS_WITH`, condition `In`, opérateurs permis selon le type, évaluation, chemin résolu depuis une classe.
- `metamodel` : format 0.7 ; classes `In` et `InValue`, littéraux de `CompareOp`.
- `app-config` : format 0.22.
- `config-schemas` : objet d'une liste `values` décrit par `InValue`.
- `default-values` : `Model.formatVersion` vaut `0.7` par défaut.
- `data-sources` : modèle vide de l'éditeur au format 0.7.
- `form-contents` : classes proposées pour une condition, `In` compris.
- `model-editor` : libellés et présentation de `In` et `InValue`, libellés des nouveaux opérateurs ; contraintes de facettes réécrites ; modèle construit de zéro au format 0.7.
- `ui-texts` : textes « vrai » et « faux » d'une valeur booléenne choisie dans une liste.
- `ui-snapshots` : capture d'une ligne `In` sur un énuméré.

## Impact

- `ortelia-model` : `condition/file.rs` (`CompareOp`, `ConditionDef::In`, `InValueDef`), vérification (`check.rs` : opérateurs selon le type, `In` ; erreurs `ConditionErrorKind`), évaluation, résolution publique d'un chemin, version du format (`MODEL_FORMAT_VERSION`), messages (`model.ftl`) et exemples.
- `ortelia-config` : version du format de `app.json` (`0.22`), schéma (`cargo xtask gen-schemas`).
- `ortelia-presentation` : champs typés d'une ligne de condition (module `form` et `form::content`), liste des opérateurs filtrée, cases des littéraux d'un `In`, filtre de la boîte de choix (`chooser`), textes « vrai » et « faux » (`ui.ftl`).
- `ortelia-ui-egui` : dessin des cases des littéraux dans une ligne ; les autres widgets existent (champ de nombre, calendrier, liste).
- Exemples : `metamodel.model.json` (format 0.7, `In`, `InValue`, littéraux, `facetteMin`, `facetteMax`), les autres fichiers de modèle (version), les `app.json` (version, libellés et présentations de l'éditeur), `base-types.json` inchangé ; `schemas/` régénérés ; `tests/metamodel_schema.rs`.
- Documentation : `CLAUDE.md`, `docs/feuille-de-route-annuaire-design.md`.

Hors périmètre : une variante insensible à la casse de contient et commence par ; `In` sur un décimal, une date-heure ou un booléen ; les libellés des littéraux d'un énuméré dans la liste de la valeur (ils appartiennent à l'application qui utilise le modèle ; l'éditeur montre leurs noms) ; filtrer la boîte de choix du chemin d'un `In` par type (une erreur de compilation le signale après Appliquer) ; l'édition typée des conditions de `app.json` (règles d'icône, `visible`), qui viendra avec l'éditeur de la configuration (incrément 19) ; la vue des problèmes (`vue-problemes`).

Critère « Fini quand » de l'incrément 15 servi par ce changement : dans l'éditeur, la valeur d'une comparaison se choisit selon le type de l'attribut comparé (liste des littéraux pour un énuméré, calendrier pour une date), et seuls les opérateurs du type sont proposés.
