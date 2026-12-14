# Tâches : noms qualifiés

## 1. Règle de nommage (`ortelia-model`, module `naming`)

- [x] 1.1 Écrire `NameIndex` (suffixes à une frontière de `.`, candidats exacts et par suffixe, clés empruntées pour un seul segment), `resolve` (`One`, `Ambiguous`, `None`) et la forme écrite (plus court suffixe qui ramène à la valeur) ; tests unitaires des scénarios de `qualified-names` (« Nom simple unique », « Nom partiellement qualifié », « Nom complet exact prioritaire », « Deux classes de même nom », « Nom simple », « Nom qualifié en cas d'homonyme »), sans modèle

## 2. Compilation des modèles (`ortelia-model`)

- [x] 2.1 Passe 1 de `compile` : index des classes et des types par nom complet (packages puis nom ; types de base sous leur nom), `DuplicateClass` et `DuplicateType` pour un même nom complet seulement ; super-classe, types et type de base résolus par la règle ; erreur `ModelError::AmbiguousName { name, candidates }` située sur la clé, avec son message dans `model.ftl` (fr, en) et son exemple ; tests des scénarios de « Résolution des noms » (`metamodel`), dont « Classes de même nom dans deux packages », « Nom ambigu » et « Type de donnée nommé comme un type de base », et « Packages imbriqués »
- [x] 2.2 `Model` : nom complet de chaque classe et de chaque énuméré, `find_class` et `find_enum` (`NameError::Unknown` ou `Ambiguous`), `class_id` réduit à `find_class(..).ok()`, `class_name` (forme écrite pour `_type_`) ; tests unitaires ; tous les tests du workspace au vert (les fichiers des exemples se compilent comme avant)

## 3. Références des données (`ortelia-model`, Store)

- [x] 3.1 Nom complet d'un objet du Store (contenants identifiés, identifiant non vide) ; `for_each_designation` par segments ; résolution des liens par la règle (`resolve_links`), doublons par le nom complet (`duplicate_identifiers`), `Designations` qui donne `Resolved` et la forme écrite ; tests des scénarios « Classe dans un package », « Contenant sans identifiant » (`qualified-names`), de « Résolution à l'ouverture » (`object-references`, dont « Nom complet exact » et « Identifiant ambigu ») et de « Identifiant en double » (`validation`)
- [x] 3.2 Test de cohérence : sur les trois modèles des exemples lus comme des données dans l'éditeur, le nom complet de chaque objet `Class` dans le Store est celui que le modèle compilé donne à sa classe
- [x] 3.3 Problème `ProblemKind::AmbiguousReference { candidates }` (noms complets triés, dix au plus), message dans `model.ftl` (fr, en) et exemple ; test du scénario « Nom ambigu » de « Référence non résolue » (`validation`)

## 4. Écriture et source modifiée (`ortelia-model`, `ortelia-service`)

- [x] 4.1 Écriture d'un lien par la forme écrite de sa cible (`Designations` construites une fois par écriture, chemin rapide pour un identifiant qui suffit) ; tests des scénarios de « Écriture par l'identifiant actuel » (`object-references`, dont « Cible qui reçoit un homonyme ») et de « Fichiers des exemples inchangés » (`qualified-names` : modèles et données des exemples lus puis réécrits à l'identique)
- [x] 4.2 Formes écrites des liens de chaque source gardées à la lecture et à l'écriture, recalculées après une transaction qui touche les noms (identifiant changé, objet désignable ou qui en contient créé, supprimé ou déplacé) ; source modifiée si l'une a changé ; tests des scénarios de « Source modifiée par le renommage d'une cible » (`object-references`, dont « Homonyme créé dans une autre source »), et d'une transaction sans nom touché qui ne rend rien modifié
- [x] 4.3 `_type_` lu par `find_class` (erreur `DataError::AmbiguousClass { name, candidates }`, message dans `data.ftl` (fr, en) et exemple) et écrit par `class_name` ; tests des scénarios de « Classe concrète donnée par `_type_` » (`data-loading`) et de « Classe concrète écrite par `_type_` » (`data-saving`)

## 5. Configuration (`ortelia-config`)

- [x] 5.1 Noms de classe de `app.json` (racine, présentations, formulaires, actions, sélecteurs, `InstanceOf`) résolus par `find_class` ; erreur `ConfigError::AmbiguousClass { name, candidates }`, message dans `config.ftl` (fr, en) et exemple ; tests des scénarios de « Noms de la configuration » (`qualified-names`)
- [x] 5.2 Clés de libellé lues par la règle (clé entière d'abord, sinon dernier segment) ; avertissement `ConfigWarning::AmbiguousLabelKey { key, lang, candidates }`, message et exemple ; tests des scénarios « Clé qualifiée » (`labels`, « Forme des clés ») et de « Clé ambiguë »

## 6. Présentation (`ortelia-presentation`)

- [x] 6.1 `Designations` gardées par révision (seulement avec des références non contenantes), recalculées avec la validation ; `shown::link_text` montre la forme écrite ; libellé cherché d'un élément par sa forme écrite ; tests des scénarios de « Référence montrée par l'identifiant de sa cible » (`object-references`, dont « Libellé qualifié par un homonyme ») et de « Clé qualifiée » côté libellés de l'arbre et de la table
- [x] 6.2 Éditeur de modèles : test du scénario « Deux classes Personne » (`model-editor`) sur une copie de `examples` : création du package `rh` et de sa classe, choix du type dans la liste, Appliquer, validation sans problème, libellés `rh.Personne` et `annuaire.Personne`, fichier enregistré qui se compile

## 7. Mesure

- [x] 7.1 `table-bench` sur 100 000 personnes en release : seuils tenus, validation et écriture comparables aux mesures d'avant (environ 7 ms et 40 ms dans WSL2) ; mesures notées dans la conception

## 8. Documentation

- [x] 8.1 `docs/architecture-couches.md` : section « Noms qualifiés » et décisions à la suite de D170
- [x] 8.2 `CLAUDE.md` (état du projet, règle des noms, messages nouveaux), `docs/feuille-de-route-annuaire-design.md` (réalisation de l'incrément 16, premier changement)

## 9. Vérifications

- [x] 9.1 `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh`) au vert
- [x] 9.2 Essai manuel dans l'éditeur, sur une copie de `examples` (deux classes `Personne`, renommage d'un package), par le porteur du projet

## 10. Retours de la revue

- [x] 10.1 Brouillon abandonné quand une de ses cibles, gardée par nom complet, ne désigne plus rien (`Draft::lost_targets`, appelé par `drop_stale_drafts`) ; test du package de la cible renommé
- [x] 10.2 Problème `ProblemKind::IdentifierSeparator` pour un identifiant désignable qui contient `.` (document et copie de travail), message dans `data.ftl` (fr, en) et exemple ; tests des scénarios de « Identifiant qui contient le séparateur »
