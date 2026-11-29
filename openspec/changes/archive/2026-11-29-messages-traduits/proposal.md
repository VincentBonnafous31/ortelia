# Proposal

## Why

Depuis `choix-langue`, l'interface d'Ortelia suit la langue courante, sauf le détail des erreurs, des avertissements et des diagnostics : ils sont rédigés en anglais par les couches basses (`Display` des erreurs de `ortelia-model`, `ortelia-config` et `ortelia-service`), et contiennent des phrases de serde_json et du système (« unknown field `x`, expected one of … », « No such file or directory (os error 2) »). Un utilisateur français voit donc une boîte « Impossible d'ouvrir l'application » dont les lignes sont en anglais.

Ce changement termine l'incrément 4 de `docs/feuille-de-route-annuaire.md` (« Choix de la langue »), dont le critère « Fini quand » est : « l'application s'affiche en français ou en anglais, et tous les libellés et messages affichés sont traduits, erreurs à l'ouverture comprises ». `choix-langue` a rempli la partie des libellés et des textes d'Ortelia ; il reste les messages des couches basses.

## What Changes

- Chaque erreur, avertissement ou diagnostic des couches basses qui peut s'afficher donne un **identifiant de message et ses paramètres**, par une correspondance exhaustive écrite à côté de son `Display` ; la présentation le rend dans la langue courante par les catalogues Fluent de `choix-langue`. Les couches basses ne dépendent pas de Fluent.
  - erreurs de `app.json` (`ConfigError`, 45 variantes), avertissements de la configuration (`ConfigWarning`), erreurs de motif de date (`PatternError`) ;
  - erreurs des fichiers de modèle (`ModelLoadErrorKind`, `ModelError`) ;
  - erreurs et diagnostics du chargement des données (`LoadErrorKind`, `DiagnosticKind`) ;
  - erreurs d'ouverture et des sources (`OpenError`, `SourceError`), qui forment le cadre : le fichier ou la source en cause.
- Les **messages de serde_json** de `app.json` et des fichiers de modèle ne sont plus affichés tels quels :
  - les erreurs de syntaxe JSON (une liste close de phrases de serde_json) sont traduites ;
  - les cinq formes d'erreur de données (clé inconnue, clé manquante, type inconnu `_type_` ou valeur d'énuméré, clé en double, type ou valeur incorrects) deviennent des erreurs structurées, traduites, qui citent les clés et les noms attendus tels quels ;
  - toute autre phrase de serde garde un cadre traduit, avec le texte anglais en dernier recours.
- Les **erreurs système** gardent leur genre (`io::ErrorKind`) au lieu de leur texte : fichier introuvable, accès refusé, dossier au lieu d'un fichier et fichier qui n'est pas en UTF-8 sont traduits ; un autre genre donne un cadre traduit suivi du texte du système.
- `WrongStructure` (une structure de fichier de données inattendue) décrit ce qui était attendu par un genre (une liste d'objets, un objet) au lieu d'une phrase anglaise.
- Les erreurs qui ne peuvent pas arriver pour une application vérifiée (`IntegrateError`, `StoreError`) ont un cadre traduit, « erreur interne », suivi de leur texte anglais.
- La boîte « Impossible d'ouvrir l'application » est rendue depuis l'erreur structurée, et suit donc la langue des textes ; la boîte des sources en échec et les avertissements sont rendus à nouveau à chaque changement de langue, comme les cadres de `choix-langue`.
- Le journal, la sortie d'erreur et la ligne de commande restent en anglais : ils gardent le `Display` actuel des erreurs, et la forme pour le journal d'une erreur de données ne cite toujours aucune valeur du fichier.
- Les catalogues sont découpés par origine des messages (`ui`, `config`, `model`, `data`, `system`) pour chacune des deux langues, réunis dans un même bundle Fluent par langue.

## Capabilities

### New Capabilities
- `error-messages` : les messages des erreurs, avertissements et diagnostics des couches basses, rendus dans la langue courante depuis leur forme structurée ; reconnaissance des messages de serde_json et des erreurs système ; couverture de chaque variante par les deux catalogues.

### Modified Capabilities
- `ui-texts` : l'exigence « Cadres des avertissements et des erreurs traduits » ne laisse plus le détail tel quel ; les catalogues complets couvrent les messages des couches basses.

## Hors périmètre

- La traduction des noms techniques cités dans les messages : clés de `app.json`, noms de classes, d'attributs, de vues et de canaux, chemins de données et de fichiers, et la description du type attendu que donne serde (`u32`, `a sequence`) restent tels quels.
- Les messages du journal, de la sortie d'erreur et de la ligne de commande (`--help`, argument non reconnu) : ils restent en anglais (décision D37).
- Les messages des bibliothèques d'interface (eframe, wgpu) et les paniques, qui ne vont qu'au journal.
- Une troisième langue des textes d'Ortelia.

## Impact

- `ortelia-model` (couche 0) : un trait de message (identifiant et paramètres) et ses implémentations pour les erreurs du modèle et du chargement ; une erreur JSON structurée commune, issue de `without_position`, partagée avec `ortelia-config` ; `WrongStructure` et `LoadErrorKind::Io` changent de forme.
- `ortelia-config` (couche 1) : implémentations pour `ConfigError`, `ConfigWarning` et `PatternError` ; `ConfigError::Syntax` porte l'erreur JSON structurée.
- `ortelia-service` (couche 2) : `OpenError::Io` et `SourceError::Io` gardent l'`io::ErrorKind` ; implémentations pour `OpenError` et `SourceError`.
- `ortelia-presentation` (couche 3) : rendu générique d'un message de couche basse, erreurs d'ouverture gardées structurées, catalogues découpés en fichiers par origine, tests de couverture des variantes.
- `ortelia-ui-egui` : la capture `open_error` est renouvelée ; les tests qui comparent des textes d'erreur anglais affichés passent au français.
- Pas de nouvelle dépendance : `fluent-bundle` et `fluent-syntax` sont déjà là. Pas de changement de format de `app.json` ni de l'état de session.
