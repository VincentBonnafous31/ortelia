# Tâches

## 1. Fichiers de modèle au format 0.9 (`ortelia-model`)

- [x] 1.1 Version `0.9` dans le code, les modèles intégrés, les exemples et les tests ; vérifier que toute la suite passe et qu'un fichier au format 0.8 est refusé en citant les deux versions.
- [x] 1.2 Clé `qualified` de `ClassDef`, drapeau hérité dans le modèle compilé, clé dans le métamodèle et dans la conversion de l'analyse, schéma régénéré ; tests : valeur par défaut, valeur héritée, schéma, conformité du métamodèle (D230).
- [x] 1.3 Nombre minimal de segments dans `NameIndex::written` et `Designations::written` ; tests des scénarios « Propriété écrite avec sa classe », « Homonyme d'un nom qualifié » et « Nom court toujours lu », et objet sans contenant identifié (D230).
- [x] 1.4 `ModelElement` dans le métamodèle, libellés de l'application de design ajustés ; tests : héritage, réécriture des trois modèles identique octet pour octet, relevé des textes montrés et captures inchangés, aucun avertissement à l'ouverture (D231).

## 2. `app.json` au format 0.28 (`ortelia-config`)

- [x] 2.1 Version `0.28` dans le code, les deux `app.json` et les tests ; vérifier que toute la suite passe et qu'un fichier au format 0.27 est refusé en citant les deux versions.
- [x] 2.2 `children`, `elements` et `texts` facultatifs, schéma régénéré ; tests des scénarios de « Listes facultatives de la configuration », dont un parcours de toutes les listes obligatoires (D232).
- [x] 2.3 `window.menu` vide ramené à absent ; tests : `Ctrl+S` pris deux fois avec une barre vide (`ortelia-config`), menus par défaut (`ortelia-presentation`) (D232).

## 3. Modèle de la configuration (`ortelia-model`)

- [x] 3.1 `app.model.json`, variante `BuiltinModel::App`, `metamodel_class` limitée au métamodèle ; tests : compilation, import par une application, métamodèle compilé une fois, conditions partagées, aucun nom commun avec le métamodèle, modèles importés de l'éditeur avec `ortelia:app` (D227, D228).
- [x] 3.2 Comparaison d'un modèle et d'un schéma dans un module commun, étendue aux types des valeurs, aux énumérations et aux familles polymorphes ; tests : métamodèle toujours conforme, et chaque scénario de « Modèle de la configuration conforme au schéma » (D233).
- [x] 3.3 Valeurs par défaut du modèle ; test de `ortelia-config` qui compare la valeur par défaut de `Application.formatVersion` à la version lue.

## 4. `app.json` comme données (`ortelia-service`, `ortelia-presentation`)

- [x] 4.1 `config.model.json`, `config.app.json` réduit à sa source, et `test_apps::copy_config_editor` ; tests : annuaire et application de design lus sans erreur ni problème, cibles des références, même nom pour deux genres, canal inconnu gardé (D229, D234).
- [x] 4.2 Aller-retour des deux configurations : objets, octets de la seconde écriture, égalité des `AppFile`, réouverture sans avertissement ; arbre sans enfant et clé absente gardés (D233).
- [x] 4.3 Relevé des textes montrés refait sur les fichiers réécrits, dans les deux langues, comparé à la référence existante (D233).
- [x] 4.4 Classe renommée suivie dans `app.json`, attribut renommé sans effet sur les chemins ; tests des deux scénarios.

## 5. Éditeur de configuration d'essai

- [x] 5.1 Libellés et présentations des classes de la configuration dans `config.app.json` ; tests de `ortelia-presentation` des scénarios « Ouverture sur l'annuaire », « Contenu de l'application dans l'arbre » et « Icône choisie dans une liste ».
- [x] 5.2 Test « Colonne modifiée et enregistrée » : seul `app.json` est écrit, et l'annuaire rouvert a la nouvelle largeur.
- [x] 5.3 `cargo xtask config-editor --out <dossier>` ; tests : dossier neuf, second lancement refusé sans rien changer ; vérifier par `cargo tree -p ortelia -e features` que l'exécutable n'active pas `test-support`.
- [x] 5.4 Capture d'image de l'éditeur de configuration ouvert sur la présentation de `Personne`, regardée avant d'être versionnée.

## 6. Documentation

- [x] 6.1 `CLAUDE.md` (état, table des documents, formats, commande `config-editor`), section 39 de `docs/architecture-couches.md` (D227 à D234), `docs/feuille-de-route-annuaire-design.md` (incrément 18 terminé, points tranchés) ; vérifier par une recherche qu'aucun document courant ne cite les formats 0.8 et 0.27, hors de l'historique des incréments.

## 7. Vérifications

- [x] 7.1 `cargo xtask gen-schemas --check`, captures d'images existantes inchangées, `table-bench` sans régression sur 100 000 personnes.
- [x] 7.2 `/code-review` sur le diff, `/simplify`, puis `/verifier` (`tools/check.sh`) au vert.
- [x] 7.3 Test manuel par le porteur du projet, sous Windows et dans WSLg : éditeur de configuration écrit par la commande, une modification enregistrée, puis l'annuaire copié rouvert.
