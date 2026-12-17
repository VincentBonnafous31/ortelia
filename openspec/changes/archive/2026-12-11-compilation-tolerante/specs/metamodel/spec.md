# Spec Delta

## ADDED Requirements

### Requirement: Compilation tolérante
La compilation d'un modèle SHALL continuer après une erreur et rendre toutes ses erreurs, chacune une seule fois et située comme toute erreur de compilation (fichier, classe, propriété). Elle SHALL rendre aussi un modèle partiel : les éléments fautifs y sont écartés, les éléments sains compilés. Un modèle qui a au moins une erreur MUST NOT servir à ouvrir une application.

#### Scenario: Deux erreurs dans deux classes
- **WHEN** le système compile un modèle dont la classe `A` a un attribut de type `Entier` et la classe `B` un attribut de type `Reel`, deux types inconnus
- **THEN** la compilation rend deux erreurs, l'une qui cite `A` et `Entier`, l'autre qui cite `B` et `Reel`

#### Scenario: Attribut au type inconnu écarté
- **WHEN** le système compile un modèle dont la classe `Personne` a l'attribut `nom` de type `String` et l'attribut `age` de type `Entier`
- **THEN** la compilation rend une erreur qui cite `age` et `Entier`, et le modèle partiel contient `Personne` avec l'attribut `nom`, sans attribut `age`

#### Scenario: Super-classe inconnue ignorée
- **WHEN** le système compile un modèle dont la classe `Releve` a pour super-classe `Inconnue`, qui n'existe pas, et déclare l'attribut `valeur`
- **THEN** la compilation rend une erreur qui cite `Releve` et `Inconnue`, et le modèle partiel contient `Releve`, sans super-classe, avec l'attribut `valeur`

#### Scenario: Cycle d'héritage coupé
- **WHEN** le système compile un modèle dont la classe `A` hérite de `B`, et `B` de `A`
- **THEN** la compilation rend une seule erreur de cycle, qui cite `A` et `B`, et dans le modèle partiel, ni `A` ni `B` n'a de super-classe

#### Scenario: Contrainte fautive écartée
- **WHEN** le système compile un modèle dont la classe `Personne` a deux contraintes, `ageConnu`, dont la condition a pour chemin `age`, qui ne désigne rien, puis `nomConnu`, dont la condition a pour chemin `nom`, un attribut de `Personne`
- **THEN** la compilation rend une erreur qui cite `Personne`, `ageConnu` et `age`, et dans le modèle partiel, `Personne` a la seule contrainte `nomConnu`

#### Scenario: Classe en double
- **WHEN** le système compile un modèle dont deux packages déclarent chacun une classe `Point`, la première avec l'attribut `x`
- **THEN** la compilation rend une erreur qui cite `Point`, et dans le modèle partiel, la classe `Point` est la première déclarée, avec l'attribut `x`

#### Scenario: Pas d'erreur en cascade
- **WHEN** le système compile un modèle dont la classe `Releve` a pour super-classe `Inconnue`, et dont la classe `Station` a une référence de contenance `releves` vers `Releve`
- **THEN** la compilation rend une seule erreur, qui cite `Releve` et `Inconnue`

### Requirement: Erreurs de lecture de tous les fichiers
Le chargement d'un modèle réparti sur plusieurs fichiers SHALL rendre l'erreur de lecture (syntaxe, clé inconnue, version) de chaque fichier fautif, et non du premier seulement. Les fichiers ne sont compilés que si tous ont été lus.

#### Scenario: Deux fichiers illisibles
- **WHEN** le système charge trois fichiers de modèle, dont le premier s'arrête au milieu d'une classe et le troisième contient la clé `atributes`
- **THEN** le chargement rend deux erreurs, l'une qui cite le premier fichier, la ligne et la colonne, l'autre qui cite le troisième fichier et la clé `atributes`, et aucune erreur de compilation

#### Scenario: Erreurs de compilation de plusieurs fichiers
- **WHEN** le système charge deux fichiers de modèle lisibles, dont chacun déclare un attribut d'un type inconnu
- **THEN** le chargement rend deux erreurs de compilation, chacune qui cite son fichier

### Requirement: Métamodèle intégré à Ortelia
Ortelia SHALL inclure dans l'exécutable le métamodèle (`examples/model-editor/metamodel.model.json`). Une application le cite dans `model.files` par le nom réservé `ortelia:metamodel`, sans fichier à côté de `app.json` (voir `app-config`). Les classes, énumérés et types de donnée qui en viennent SHALL être reconnus comme ceux du métamodèle intégré (voir `model-analysis`). Le métamodèle intégré MUST se compiler sans erreur ; un test le vérifie.

#### Scenario: Métamodèle intégré compilé
- **WHEN** le système compile le métamodèle intégré
- **THEN** la compilation réussit, sans erreur, et la classe `Model` du modèle compilé est reconnue comme celle du métamodèle intégré

#### Scenario: Classes de l'éditeur avec le métamodèle intégré
- **WHEN** le système charge le métamodèle intégré, cité par `ortelia:metamodel`, avec `examples/model-editor/editor.model.json`
- **THEN** le chargement réussit ; `Workspace.model` a pour type la classe `Model` du métamodèle intégré, et `BaseTypes.types` la classe `BaseType` du métamodèle intégré

#### Scenario: Classe homonyme d'un autre fichier
- **WHEN** le système charge un fichier de modèle d'une application qui ne cite pas `ortelia:metamodel` et déclare, dans le package `donnees`, une classe `Model`
- **THEN** le chargement réussit, et cette classe `Model` n'est pas reconnue comme celle du métamodèle intégré

### Requirement: Package `ortelia` réservé
Un fichier de modèle d'une application, autre que le métamodèle intégré, MUST NOT déclarer de package nommé `ortelia`, à quelque profondeur que ce soit : son chargement échoue avec une erreur qui cite le fichier et le package `ortelia`. Cette règle vaut pour les fichiers de modèle d'une application, cités par `model.files` ; un modèle compilé comme les données d'une application, tel celui qu'édite l'éditeur de modèles, n'est pas concerné.

#### Scenario: Package `ortelia` déclaré par une application
- **WHEN** le système charge un fichier de modèle d'une application qui déclare un package `ortelia`
- **THEN** le chargement échoue avec une erreur qui cite le fichier et le package `ortelia`

#### Scenario: Copie du métamodèle citée par son chemin
- **WHEN** une application cite dans `model.files` une copie de `metamodel.model.json` par son chemin, au lieu de `ortelia:metamodel`
- **THEN** le chargement échoue avec une erreur qui cite cette copie et le package `ortelia`

#### Scenario: Métamodèle édité comme des données
- **WHEN** l'éditeur de modèles est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`
- **THEN** l'éditeur s'ouvre sans erreur, et l'analyse du modèle édité ne rend aucune erreur de compilation
