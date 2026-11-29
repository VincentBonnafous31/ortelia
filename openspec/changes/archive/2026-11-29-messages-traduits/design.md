# Design

## Context

`choix-langue` a mis en place la langue courante, les catalogues Fluent (`fluent-bundle` 0.16.0, `fluent-syntax` 0.12.0 pour les tests) et le rendu des textes d'Ortelia par la présentation (module `texts` de `ortelia-presentation` : enum `Message`, `Catalog`, `refresh_texts`). Le détail des erreurs y est encore le `Display` anglais des couches basses.

État du code :

- **Erreurs structurées presque partout.** Les enums des couches basses portent déjà leurs paramètres : `ConfigError` (45 variantes), `ConfigWarning` (3) et `PatternError` (3) dans `ortelia-config` ; `ModelLoadErrorKind` (3), `ModelError` (11), `LoadErrorKind` (9), `DiagnosticKind` (1), `IntegrateError` (3) et `StoreError` (7) dans `ortelia-model` ; `OpenError` (3) et `SourceError` (3) dans `ortelia-service`. La présentation reçoit déjà les erreurs des sources et les avertissements sous cette forme (`AppContext::sources()`, `warnings()`).
- **Trois pertes de structure.**
  - Les erreurs de syntaxe de `app.json` et des fichiers de modèle gardent la phrase de serde_json (`ConfigError::Syntax` et `ModelLoadErrorKind::Syntax`, champ `message`, tous deux remplis par `without_position` de `ortelia_model::metamodel`).
  - Les erreurs de lecture gardent le texte de l'`io::Error` (`OpenError::Io`, `SourceError::Io`, `LoadErrorKind::Io`, champ `message`).
  - `LoadErrorKind::WrongStructure { expected: String }` contient une phrase anglaise (« an array of objects »).
- **Erreurs d'ouverture mises à plat.** `open_error_lines` (présentation) transforme l'`OpenError` en `Vec<String>` anglais, qui sert à la fois à la boîte, à la sortie d'erreur et au journal.
- **Deux formes pour une erreur de données.** `LoadError` a un `Display` pour le journal, sans valeur, clé ni nom de classe tirés du fichier, et `user_message()` pour l'écran, qui les cite (exigence « Valeur fautive absente du journal » de `data-loading`).

## Goals / Non-Goals

**Goals:**
- Rendre dans la langue des textes d'Ortelia chaque erreur, avertissement et diagnostic affiché, depuis sa forme structurée, sans que les couches basses dépendent de Fluent.
- Remplacer les phrases de serde_json et du système par des erreurs structurées, avec un dernier recours pour ce qui n'est pas reconnu.
- Garder au journal et sur la sortie d'erreur le `Display` anglais actuel, sans valeur des fichiers de données.
- Détecter par un test un genre d'erreur sans message, un message sans exemple, ou un paramètre oublié.

**Non-Goals:**
- Traduire les noms techniques (clés, classes, chemins) et le type attendu décrit par serde (`u32`, `a sequence`).
- Changer les textes du journal, de la sortie d'erreur ou de la ligne de commande.
- Traduire les messages des bibliothèques d'interface et les paniques.

## Decisions

### D1. Un message de couche basse : identifiant et paramètres, par un trait de la couche 0

Nouveau module `message` de `ortelia-model` (couche 0, donc visible de toutes les couches) :

```rust
/// A message to show to the user, in a language chosen by the presentation.
pub struct UserMessage {
    /// The identifier of the message in the catalogs, as `config-unknown-root`.
    pub id: &'static str,
    pub args: Vec<(&'static str, MessageArg)>,
}

pub enum MessageArg {
    Text(String),            // a name, a path, a value: shown as it is
    Count(usize),            // a number, which chooses the plural form
    List(Vec<String>),       // allowed keys or values, joined by the presentation
    Message(Box<UserMessage>), // a nested error, rendered first
}

pub trait ToUserMessage {
    fn user_message(&self) -> UserMessage;
}
```

Chaque enum d'erreur qui peut s'afficher implémente `ToUserMessage` par un `match` exhaustif, écrit dans le même fichier que son `Display` : une nouvelle variante ne compile pas tant qu'elle n'a pas son identifiant. C'est l'équivalent de `MessageSourceResolvable` de Spring en Java (un code et ses arguments, résolus plus tard par une `MessageSource`), ou d'une fonction virtuelle `messageKey()` en C++.

- Les identifiants sont préfixés par l'origine : `config-…`, `model-…`, `data-…`, `system-…`, `open-…`, `source-…`.
- `MessageArg::List` évite de joindre les listes en anglais dans les couches basses : la présentation les rend `` `a`, `b`, `c` `` (les noms techniques entre accents graves, comme dans le `Display`).
- `MessageArg::Message` sert aux erreurs imbriquées : `ConfigError::InvalidPattern` porte une `PatternError`, `ModelLoadErrorKind::Compile` une `ModelError`, `OpenError::App` ses `ConfigError`, `SourceError::Data` ses `LoadError`. La présentation rend d'abord le message intérieur, puis le passe comme texte au message extérieur.
- `LoadError::user_message()` (qui renvoyait une `String` anglaise) devient l'implémentation de `ToUserMessage` : elle garde la valeur fautive, la clé inconnue ou le nom de classe inconnu, réduits à 40 caractères, comme paramètres. Le `Display` pour le journal ne change pas.
- Le trait ne porte pas la langue : les couches basses ne savent rien de Fluent ni des langues.

Alternatives écartées :
- *Un grand `match` dans la présentation*, de chaque variante vers un `Message` typé : environ 90 bras loin des erreurs, et l'enum `Message` grossit d'autant. Il garderait tout dans la présentation, mais séparerait le texte d'une erreur de sa définition.
- *Fluent dans les couches basses* : une dépendance d'interface sous la présentation, contraire à D25.
- *`&'static str` et `Cow` pour les paramètres* : les erreurs sont rares, et les allocations de leurs paramètres ne comptent pas.

### D2. Rendu générique par la présentation

`Catalog` (module `texts`) gagne `fn user_text(&self, language, &UserMessage) -> String` : il convertit les paramètres en `FluentArgs` (texte, nombre, liste jointe, message imbriqué rendu récursivement) et rend le message par le même chemin que les textes d'Ortelia, avec un avertissement au journal pour un message ou un paramètre introuvable. Le message rendu ne va jamais au journal : l'avertissement cite l'identifiant et le nom du paramètre, pas sa valeur.

L'enum `Message` reste pour les textes propres à Ortelia, typés ; les messages des couches basses passent par `user_text`. `refresh_texts` rend les erreurs des sources, les avertissements et leurs diagnostics par `user_text`, dans le cadre `SourceLine` déjà traduit : un changement de langue les rend à nouveau sans relire les fichiers.

### D3. Erreurs d'ouverture gardées structurées

`AppState` garde l'`OpenError` au lieu d'un `Vec<String>` :

- la boîte « Impossible d'ouvrir l'application » est rendue par `refresh_texts` : pour `OpenError::App`, une ligne par `ConfigError` dans le cadre `open-file-line` (« `{file}` : `{detail}` ») ; pour les autres, une ligne ;
- `open_errors()`, lu par l'exécutable pour la sortie d'erreur et le journal, rend les mêmes lignes en anglais par le `Display`, comme aujourd'hui ;
- `with_open_errors(Vec<String>, TextLanguage)` devient `with_open_error(OpenError, TextLanguage)` ; les tests et la capture `open_error` construisent l'erreur par ses variantes (deux `ConfigError` dans un `OpenError::App`).

### D4. Une erreur JSON structurée commune

Nouveau type `JsonError` de `ortelia-model` (module `json_error`), construit depuis un `serde_json::Error` par `JsonError::from_serde`, qui remplace `without_position` :

```rust
pub struct JsonError { pub line: usize, pub column: usize, pub kind: JsonErrorKind }

pub enum JsonErrorKind {
    Syntax(SyntaxFault),                                  // a closed list, see below
    UnknownKey { key: String, expected: Vec<String> },     // unknown field
    MissingKey { key: String },                           // missing field
    UnknownValue { value: String, expected: Vec<String> }, // unknown variant (_type_, format…)
    DuplicateKey { key: String },                         // duplicate field
    WrongType { found: String, expected: String },        // invalid type
    WrongValue { found: String, expected: String },       // invalid value
    Other { message: String },                            // anything else, as serde says it
}
```

`ConfigError::Syntax` et `ModelLoadErrorKind::Syntax` portent un `JsonError`. Leur `Display` reste celui d'aujourd'hui (« line L, column C: <phrase de serde> ») : `JsonError` garde de quoi le refaire.

- **Syntaxe** : quand `serde_json::Error::classify()` vaut `Syntax` ou `Eof`, la phrase (sans sa position) est comparée exactement aux 23 phrases de l'`ErrorCode` de serde_json 1.0.154 (« EOF while parsing an object », « expected `,` or `}` », « trailing comma »…), qui donnent chacune une variante de `SyntaxFault` ; une phrase inconnue donne `Other`.
- **Données** (`classify()` vaut `Data`) : reconnaissance des six formes de `serde::de::Error` 1.0.229 par leur début : `` unknown field ` ``, `` missing field ` ``, `` unknown variant ` ``, `` duplicate field ` ``, `invalid type: `, `invalid value: `. La liste des noms permis (« expected one of `a`, `b` », « expected `a` », « there are no fields ») est découpée en noms. Pour `invalid type` et `invalid value`, `found` est la description de serde (`string "grande"`, `integer `-1``) et `expected` son type attendu, tous deux affichés tels quels. Le reste donne `Other`.
- Les phrases de serde ne changent pas d'une version corrective à l'autre ; un test par forme et par phrase de syntaxe, sur un vrai `serde_json::Error`, signale tout changement à la montée de version.

Les fichiers de données ne sont pas concernés : leur lecteur ne garde pas la phrase de serde (`LoadErrorKind::Syntax { line, column }`).

### D5. Erreurs système : le genre plutôt que le texte

`OpenError::Io`, `SourceError::Io` et `LoadErrorKind::Io` gardent l'`io::ErrorKind` (type de la bibliothèque standard, `Copy` et `Eq`) à côté du texte du système :

```rust
Io { file: PathBuf, kind: io::ErrorKind, message: String }
```

`NotFound`, `PermissionDenied`, `IsADirectory` et `InvalidData` (un `read_to_string` sur un fichier qui n'est pas en UTF-8) ont chacun leur message ; un autre genre donne `system-other` (« erreur système : `{message}` »), avec le texte du système, déjà dans la langue du système sous Windows. Le `Display` (journal, sortie d'erreur) ne change pas.

### D6. Structure attendue et erreurs internes

- `LoadErrorKind::WrongStructure { expected: String }` devient `WrongStructure { expected: Structure }`, avec un enum `Structure` (une liste d'objets, un objet, …) qui donne un message par cas ; le `Display` garde ses phrases anglaises.
- `IntegrateError` et `StoreError` ne peuvent pas arriver pour une application vérifiée : un seul message, `internal-error` (« erreur interne : `{detail}` »), dont le paramètre est leur `Display` anglais. Cela évite dix messages qu'aucun utilisateur ne doit voir.

### D7. Catalogues découpés par origine

Les catalogues deviennent des dossiers : `locales/fr/{ui,config,model,data,system}.ftl` et de même pour `en`. Chaque fichier est inclus par `include_str!` et ajouté au même `FluentBundle` de sa langue (`add_resource` par fichier). Un identifiant présent dans deux fichiers d'une même langue est refusé par un test. Les tests de `choix-langue` (mêmes messages et mêmes paramètres dans les deux langues) portent sur la réunion des fichiers.

### D8. Exemples de chaque variante et tests de couverture

Rust ne sait pas énumérer les variantes d'un enum sans macro ; la couverture se vérifie donc à partir d'exemples, croisés avec les catalogues dans les deux sens :

- chaque crate des couches basses fournit, derrière une feature `test-support`, une fonction `message_samples() -> Vec<UserMessage>`, avec un exemple de chaque variante qui peut s'afficher ; la présentation active cette feature dans ses dépendances de développement seulement (`[dev-dependencies]`), donc l'exécutable ne la compile pas ;
- un test de `texts` vérifie :
  - chaque exemple a son message dans les deux catalogues, avec exactement les paramètres de l'exemple (via l'arbre de `fluent-syntax`, comme les tests de `choix-langue`), et se rend sans erreur ;
  - chaque message des fichiers `config`, `model`, `data` et `system` est employé par au moins un exemple (un message sans exemple signale une variante sans exemple, ou un message mort) ;
- dans chaque crate, le `match` exhaustif de `user_message()` oblige à donner un identifiant à toute nouvelle variante.

Le cas oublié (une variante ajoutée avec un identifiant, mais sans exemple ni message) n'est pas détecté par un test : seul un exemple fait entrer une variante dans la vérification. La revue s'appuie sur la proximité des trois endroits : l'enum, son `user_message()` et `message_samples()` dans le même fichier.

### D9. Rédaction des messages

Le catalogue anglais reprend les phrases du `Display` actuel, pour que l'écran en anglais ne change presque pas ; le catalogue français les traduit, avec les espaces de la typographie française (« ligne 4, colonne 9 : … »). Les noms techniques restent entre accents graves, comme aujourd'hui.

## Risks / Trade-offs

- [Dépendance au texte de serde] → La reconnaissance repose sur des phrases de serde et serde_json. Mitigation : un test par phrase et par forme, sur une vraie erreur de serde_json ; une phrase non reconnue tombe dans `Other`, affichée en anglais dans un cadre traduit, sans perte d'information.
- [Volume] → Environ 90 messages dans chaque langue, et de nombreux tests qui comparent des textes anglais. Mitigation : les tâches avancent couche par couche (modèle, configuration, service, présentation) en gardant le `Display` intact : les tests des couches basses, qui portent sur le `Display`, ne changent presque pas ; seuls ceux de la présentation et de l'interface passent aux textes rendus.
- [Variante sans exemple] → Non détectée par un test (D8). Mitigation : trois endroits voisins dans le même fichier, et la revue de code.
- [Taille de l'exécutable] → Les catalogues grossissent de quelques dizaines de kilo-octets de texte inclus : négligeable devant l'exécutable.
- [`io::ErrorKind` non exhaustif] → L'enum de la bibliothèque standard est `#[non_exhaustive]` ; le `match` a donc un bras par défaut (`system-other`), qui est le comportement voulu.

## Écarts à la réalisation

- `OpenError` et `SourceError` n'implémentent pas `ToUserMessage`, qui rend un seul message : elles ont une méthode `user_messages()`, qui rend une ligne par erreur (une par `ConfigError` d'un `OpenError::App`, une par `LoadError` d'un `SourceError::Data`). `OpenError::lines()` rend les mêmes lignes en anglais pour le journal et la sortie d'erreur ; elle remplace la fonction `open_error_lines` de la présentation.
- Un seul cadre `system-file-line` (« `{file}` : `{detail}` », fonction `file_line` de `ortelia-model`), dans `system.ftl`, sert aux lignes des erreurs d'ouverture et des sources, au lieu de `open-file-line` prévu par D3 et d'un cadre propre aux sources. Une erreur système survenue pendant la lecture d'un fichier de données (un dossier à la place du fichier, sous Linux) y est donnée avec le chemin du fichier : `SourceError::user_messages` reçoit le fichier de la source.
- `AppState` ne garde que l'`OpenError` et ses lignes traduites ; `open_errors()` calcule les lignes anglaises à la demande.
- `ModelError::InvalidBounds` passe ses bornes en textes, car elles peuvent être négatives (`MessageArg::Count` est un `usize`).
