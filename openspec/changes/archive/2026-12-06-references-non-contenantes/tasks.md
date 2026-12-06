# Tâches : references-non-contenantes

Chaque tâche laisse le workspace compilable et les tests au vert. Les commandes se lancent dans WSL2, avec `CARGO_TARGET_DIR=~/target/ortelia`.

## 1. Formats : modèles 0.3, `app.json` 0.14

- [x] 1.1 Passer les fichiers de modèle au format 0.3 sans encore de référence non contenante : version attendue `0.3`, `ReferenceDef::containment` (`true` par défaut), suppression de `AttributeDef::refers_to` (design.md, D1) ; `formatVersion` à `0.3` dans tous les `*.model.json` du dépôt et des tests ; dans `metamodel.model.json`, `Attribute.refersTo` retiré et `Reference.containment` ajouté (`Boolean`, `defaultValue` `true`), les quatre attributs qui portaient `refersTo` (`superClass`, `Attribute.type`, `Reference.type`, `baseType`) gardés provisoirement comme des attributs `Identifier`, sans cette clé ; schémas régénérés. Vérifier :
  - un test par scénario de l'exigence « Version du format des fichiers de modèle », et les scénarios « Contenance par défaut » et « Clé `refersTo` » de « Références non contenantes » (delta de `metamodel`) ;
  - le scénario « Clé `containment` » de « Lecture seule et contenance dans les schémas » (`config-schemas`), le test du métamodèle contre le schéma passe, et `cargo xtask gen-schemas --check` se termine avec le code 0.
- [x] 1.2 Passer `app.json` au format 0.14 avec la clé `readOnly` d'une source (`SourceDef::read_only`, `CheckedSource`, design.md, D7), sans encore d'effet ; `APP_FORMAT_VERSION`, les textes `app.json` des tests et les deux exemples au format 0.14 ; schémas régénérés ; `CLAUDE.md` mis à jour (formats cités). Vérifier :
  - un test par scénario de « Version du format » et de « Source en lecture seule déclarée » (sauf « Sources de l'éditeur », tâche 6.1) du delta d'`app-config`, et le scénario « Application de l'annuaire » ;
  - le scénario « Clé `readOnly` » de `config-schemas`, et `cargo xtask gen-schemas --check` se termine avec le code 0.

## 2. Modèle : références non contenantes et Store

- [x] 2.1 Compiler les références non contenantes (design.md, D1) : `Reference::is_containment()`, `Class::identifier()`, ensemble des classes désignables dans `Model` ; nouvelles variantes de `ModelError` (cible sans identifiant, identifiant double, identifiant qui n'est pas un texte), avec leur bras dans `user_message()`, leur exemple dans `message::samples()` et leur message dans `locales/fr/model.ftl` et `locales/en/model.ftl`. Vérifier : un test par scénario restant de « Références non contenantes » (`metamodel`), et les tests de couverture des catalogues (`texts`) passent.
- [x] 2.2 Ajouter les cases de liens au Store (design.md, D2) : `Slot::Link`, `Slot::Unresolved`, table `link_lists`, `Link`, `LinkRef`, `Store::link` et `Store::links` ; parcours et navigation de contenance qui ignorent ou refusent une référence non contenante ; `Builder::set_unresolved` et `push_unresolved`, recopiés par `absorb`. Vérifier : le test de taille de `Slot` (16 octets) passe toujours ; des tests du Store sur un petit modèle de test (lien posé, lu, liste dans l'ordre, sous-arbre sans les objets désignés, fragment intégré avec ses identifiants) ; le scénario « Sous-arbre sans les objets désignés » de « Lien vers un objet » (`object-references`) sur ce modèle.
- [x] 2.3 Résoudre les liens (design.md, D4) : `Document::resolve_links`, index par classe cible et identifiant, `Unresolved` (`NotFound`, `Ambiguous`), sans transaction ni révision ; aucun travail sans référence non contenante. Vérifier, sur un petit modèle de test : cible trouvée dans un autre fragment intégré, cible d'une sous-classe, identifiant introuvable et ambigu gardés non résolus, révision inchangée.
- [x] 2.4 Suppression d'une cible (design.md, D5) : dans `Edit::delete` et `delete_many`, les liens vers un objet supprimé deviennent `Unresolved` avec son identifiant ; aucun parcours si aucune classe supprimée n'est désignable. Vérifier : tests du Document sur le modèle de test (suppression simple, en lot, d'un ancêtre de la cible ; l'objet qui portait la référence reste) ; `cargo run --release -p ortelia-presentation --example table-bench` sur un annuaire de 100 000 personnes donne des temps du même ordre qu'avant le changement (noter les deux mesures dans le compte rendu de la tâche).
  - Mesures (WSL2, 100 000 personnes, ms, main puis branche) : ouverture 111,0 et 106,7 ; tri initial 41,6 et 41,4 ; tri par `nom` 7,7 et 7,4 ; préparation du filtre 90,3 et 89,3 ; filtre `dup` 2,2 et 2,5 ; dépliage 0,8 et 0,8 ; écriture 44,1 et 44,0.

## 3. Service : lecture, résolution, écriture

- [x] 3.1 Lire les références non contenantes en JSON (design.md, D3) : texte, tableau de textes ou `null`, sinon l'erreur de structure `Structure::Text` (message dans `data.ftl` des deux langues, exemple dans `message_samples()`). Vérifier : les scénarios « Référence non contenante lue » et « Objet au lieu d'un identifiant » du delta de `data-loading`, sur le métamodèle (encore avec ses attributs `Identifier`, donc sur un modèle de test pour le premier si besoin), et les tests existants du lecteur passent.
- [x] 3.2 Résoudre à l'ouverture et ranger les diagnostics (design.md, D4) : `AppContext::open` appelle `resolve_links` après la dernière source ; `DiagnosticKind::UnresolvedReference` et `AmbiguousReference`, chemin de la donnée calculé depuis les conteneurs, rangés dans la source qui contient la référence ; `Display` sans identifiant, message `data.ftl` avec l'identifiant (fr et en, exemples dans `message_samples()`). Vérifier, sur une application de test à deux sources : cible dans l'autre source, introuvable, ambiguë, aucune source modifiée après l'ouverture ; le scénario « Identifiants absents du journal » (`object-references`), journal capturé.
- [x] 3.3 Écrire les liens et suivre les renommages (design.md, D6) : `json/write.rs` écrit l'identifiant actuel, l'identifiant gardé, un tableau pour une liste, rien pour un lien vers un objet sans identifiant ; `touches` compte un changement d'identifiant dans les sources qui le désignent. Vérifier, sur l'application de test : les scénarios « Liste de liens » de « Écriture par l'identifiant actuel » et « Cible et référence dans deux sources » de « Source modifiée par le renommage d'une cible » (`object-references`).
- [x] 3.4 Sources en lecture seule dans le service (design.md, D7) : jamais comptées dans `modified_sources`, jamais écrites par `save` ; `is_read_only`, `holds_read_only`, `is_single_source_head`. Vérifier, sur l'application de test avec une source en lecture seule : elle n'est ni modifiée ni écrite, même après un changement forcé de sa branche par le Document ; tests des trois prédicats.

## 4. Configuration : chemins montrés et branches

- [x] 4.1 Résoudre les chemins montrés en `Shown` (design.md, D8) : libellé, gabarit, colonnes, champs, `IsSet` ; champ d'une référence limité à `TextField` ; `Compare` et `features` refusent une référence ; les chemins de branche (cibles, données, enfants d'arbre, `Create`) refusent une référence non contenante (`ConfigError::NotContainment` et les autres nouvelles variantes, messages dans `config.ftl` des deux langues, exemples dans `message::samples()`). Vérifier, sur des copies du métamodèle passé à ses références non contenantes dans un modèle de test, ou sur un petit modèle de test :
  - un test par scénario de « Référence non contenante montrée par une présentation » et de « Contenance exigée » du delta d'`app-config` (sauf « Gabarit de l'éditeur », tâche 6.1) ;
  - le scénario « Référence renseignée » de « Conditions vérifiées contre la classe » (`conditions`), et les tests de couverture des catalogues passent.

## 5. Présentation : valeurs, formulaire, actions

- [x] 5.1 Montrer une référence (design.md, D9) : texte d'une valeur montrée pour `Shown::Link` dans les cellules (tri, filtre), libellés, gabarits et champs ; champ désactivé, hors de la copie de travail ; `IsSet` d'une référence. Vérifier, sur une application de test de `ortelia-presentation` : texte d'un lien, d'une référence non résolue, d'une liste (`, `), tri et filtre d'une colonne de références ; le scénario « Super-classe renseignée » de « Évaluation d'une condition » (`conditions`), sur une application de test équivalente si l'éditeur n'est pas encore migré.
- [x] 5.2 Formulaire déduit avec les références non contenantes, après les attributs, widget `TextField` (design.md, D9). Vérifier : les scénarios « Annuaire sans formulaire » et « Widgets de l'annuaire déduit » passent toujours ; un test du formulaire déduit d'une classe à références non contenantes sur l'application de test (les scénarios de l'éditeur viennent en 6.2).
- [x] 5.3 Lecture seule et objet d'une source simple dans la présentation (design.md, D7) : champs désactivés et intentions ignorées pour un objet en lecture seule ; `Create` et `Delete` non applicables selon `read-only-sources` et l'exigence « Objet d'une source simple non supprimable » d'`actions` ; menus contextuels recalculés. Vérifier, sur l'application de test : formulaire désactivé et intention ignorée, actions non applicables (objet en lecture seule, objet qui tient la branche, objet d'une source simple), menu vide non ouvert.

## 6. Éditeur de modèles

- [x] 6.1 Migrer l'éditeur (design.md, D10) : `metamodel.model.json` aux références non contenantes (`superClass` première référence de `Class`), `editor.model.json`, `base-types.json`, `app.json` (racine `Workspace`, deux sources, présentations, libellés `fr` et `en`, trois niveaux dépliés) ; trois icônes dessinées pour Ortelia (`espace`, `types-de-base`, `type-de-base`), regardées sur fond sombre et clair ; test de `ortelia-model` qui compare `base-types.json` aux types de base connus ; le test du métamodèle contre le schéma traite les références non contenantes et ignore les classes de l'éditeur. Mettre à jour les lignes de l'éditeur dans `CLAUDE.md`. Vérifier :
  - un test par scénario de « Métamodèle décrit avec lui-même » et « Fichiers de modèle lus comme des données » du delta de `metamodel`, et de « Métamodèle conforme au schéma des fichiers de modèle » de `config-schemas` ;
  - le scénario « Super-classe écrite » de `data-saving` ;
  - les scénarios « Sources de l'éditeur » et « Gabarit de l'éditeur » du delta d'`app-config` ;
  - les scénarios « Super-classe d'une classe » de « Lien vers un objet », et ceux de « Résolution à l'ouverture » de `object-references`, sur `examples/model-editor` et ses copies.
- [x] 6.2 Vérifier l'éditeur migré par des tests de `ortelia-presentation` (`AppState::open`, copies de `examples` dans un dossier temporaire pour les enregistrements). Vérifier :
  - un test par scénario des exigences modifiées et ajoutées du delta de `model-editor` ;
  - les scénarios restants de `object-references` (« Suppression d'une cible », « Écriture par l'identifiant actuel » : « Classe renommée », « Référence montrée par l'identifiant de sa cible ») ;
  - les scénarios de `read-only-sources` ;
  - le scénario « Modèle de l'éditeur » d'`actions` ;
  - les scénarios « Classe du métamodèle » et « Widget d'une référence » de `form-view`.
- [x] 6.3 Mettre à jour les tests egui_kittest de l'éditeur (`ortelia-ui-egui`) et les captures `model_editor` et `model_editor_light` (`UPDATE_SNAPSHOTS=1`) ; regarder les deux images avant de les versionner. Vérifier : les scénarios « Éditeur conforme » et « Éditeur en thème clair conforme » de `ui-snapshots` passent avec les nouvelles références, et les autres captures sont inchangées.

## 7. Documents et intégration

- [x] 7.1 Mettre à jour `docs/architecture-couches.md` (nouvelles décisions : liens et références non résolues dans le Store, résolution à l'ouverture hors journal, suppression d'une cible ; sources en lecture seule), `docs/feuille-de-route-editeur-modeles.md` (incrément 10 : premier changement fait, point du critère « Fini quand » rempli) et la ligne d'état de `CLAUDE.md` (et le tableau des documents pour `editor.model.json` et `base-types.json`). Vérifier : les documents citent les formats 0.3 et 0.14, `containment`, `readOnly` et les types de base en objets ; aucun ne renvoie à `docs/cadrage-prive/`.
- [x] 7.2 Essai manuel, par l'utilisateur (`/lancer`, ou version Windows compilée en local), sur une copie de `examples` (`cp -r examples ~/examples-copie && tools/launch.sh -- ~/examples-copie/model-editor`) :
  - voir l'espace de travail, le modèle et les types de base dans l'arbre, en français puis en anglais ;
  - renommer la classe `Personne`, appliquer, voir le libellé de la référence `personnes` suivre, enregistrer, et lire `"type"` dans le fichier ;
  - supprimer une classe désignée et voir la référence garder son identifiant ;
  - vérifier qu'un type de base n'est ni modifiable ni supprimable ;
  - ouvrir l'annuaire et vérifier qu'il fonctionne comme avant.
- [x] 7.3 Lancer `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy pour Linux et Windows, tests, règle des couches, schémas, test de fumée), et corriger ce qu'ils trouvent. Vérifier : `tools/check.sh` se termine sans erreur.

## Workflow follow-up

- Commit et pull request sur demande de l'utilisateur, puis archivage du changement (`/openspec-archive-change`) sur la même branche, avant la fusion de la pull request.
- Changements suivants de l'incrément 10 : `choix-reference`, puis `suppression-designee`.
