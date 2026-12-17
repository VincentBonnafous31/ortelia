# Conception : vue des problèmes

## Context

Voir `proposal.md` pour la motivation. État actuel utile :

- **Problèmes.** Les problèmes de validation sont calculés par la présentation, une fois par révision (`ValidationState`, module `validation` de `ortelia-presentation`), dans l'ordre du document. Ce sont des `Problem` structurés de `ortelia-model` (objet, propriété, position, sévérité, genre de règle). Ils sont rendus en texte à la demande : bandeau, infobulle d'un champ, boîte « Problèmes de validation ». Leur forme a été choisie à l'incrément 11 pour une vue des problèmes : identité stable, message par identifiant et paramètres.
- **Un seul document.** L'application n'a qu'un `Document` (`AppContext`, `ortelia-service`). Le chemin `data` d'une table est vérifié contre le modèle de l'application, et `CheckedTableView` désigne sa liste et sa classe par des indices de ce modèle.
- **Colonnes d'une table.** Elles viennent de la présentation de la classe de sa liste ; sans présentation, elles sont déduites des attributs de la classe, dans l'ordre du modèle. Les en-têtes et les textes des littéraux sont cherchés par un `LabelLookup`.
- **Broker.** Un `Event` porte des `ObjectId` sans document. Un widget qui applique un événement reçu n'en envoie aucun : c'est ce qui exclut les boucles.
- **Arbre.** `TreeView::receive` garde les objets reçus qu'il peut montrer (`can_show`), sans rien déplier ni défiler. L'interface fait défiler l'arbre quand le compteur `cursor_moves` change.
- **Table et sélection.** `TableView::prepare` retire de la sélection les objets qui ne sont plus dans la liste, et rend l'événement de la nouvelle sélection.
- **Identifiants.** Le Store ne réutilise jamais un `ObjectId`, même après une suppression. Un document dont on remplacerait le contenu à chaque révision grossirait donc pendant toute la session.

## Goals / Non-Goals

**Goals :**
- un document dérivé, calculé par Ortelia, montré par une table générique, sans changer le broker ni le modèle de l'application ;
- des notions qui resserviront au mode design : un document à côté de celui de l'application, une vue qui le désigne, et une sélection qui désigne des objets de l'autre document.

**Non-Goals :**
- un mécanisme général de documents déclarés dans `app.json`. Le seul document dérivé est celui des problèmes, désigné par un nom réservé ;
- une table qui reçoit une sélection dans le document des problèmes ;
- des cellules à icône.

## Decisions

### D1. Les problèmes dans un document dérivé, à part (`ortelia-presentation`)

Le document des problèmes est un `Document` propre, tenu par la présentation dans `OpenedApp`, à côté du document de l'application. Il est en lecture seule : aucune action, aucune source, aucune validation, aucun enregistrement.

Alternative écartée : une branche `problems` dans le document de l'application. Elle a trois défauts :
- **une boucle** : remplir la branche est une transaction, donc une révision, donc une nouvelle validation ;
- **des cibles limitées** : un problème ne pourrait désigner que des objets à identifiant, puisqu'une référence non contenante en exige un, et la plupart des objets fautifs n'en ont pas (une condition, par exemple) ;
- **un modèle imposé** : chaque application devrait prévoir `Problem` dans son modèle.

### D2. Modèle intégré `ortelia:problems` (`ortelia-model`)

Le modèle est un fichier de modèle au format courant, inclus dans la crate par `include_str!` : `crates/ortelia-model/builtin/problems.model.json`, package `ortelia`. Il est compilé une fois, à la première demande, par une `LazyLock<Arc<Model>>`. C'est l'équivalent d'une variable `static` locale de C++ initialisée au premier passage, ou de l'idiome du « holder » paresseux en Java. Il est exposé par `metamodel::builtin` à côté du métamodèle, sous le nom réservé `ortelia:problems`.

Le modèle :
- une racine `Problems`, dont la liste `problems` contient des `Problem` ;
- un `Problem` a cinq attributs, dans cet ordre :
  - `severity` : énuméré `Severity`, propre à ce modèle, aux littéraux `ERROR`, `WARNING`, `INFO` ;
  - `message` : texte, obligatoire ;
  - `object` : texte, obligatoire ;
  - `feature` : texte, facultatif ;
  - `location` : texte, facultatif.

Ce modèle est distinct de celui de l'application. Une classe `Problem` de l'utilisateur ne le gêne donc pas, et son énuméré `Severity` ne heurte pas celui du métamodèle.

Les colonnes de la table sont celles que la table déduit déjà d'une classe sans présentation : les attributs dans l'ordre du modèle. L'ordre des attributs de `Problem` donne donc l'ordre des colonnes, et l'ordre des littéraux donne le tri par gravité (le tri d'un énuméré suit l'ordre de ses littéraux).

### D3. Le lien vers l'objet fautif, hors du Store (`ortelia-presentation`)

Le module `problems` de `ortelia-presentation` construit le document et garde, à côté de lui :
- `targets` : l'objet fautif de chaque problème, un `ObjectId` du document de l'application ;
- `keys` : la clé de chaque problème ;
- une table de chaque objet `Problem` vers son indice dans ces deux listes (`HashMap<ObjectId, usize>`).

Ce lien n'est pas une référence du modèle. Il vaut pour tout objet, avec ou sans identifiant, et ne demande aucune notion de référence entre documents dans le Store. C'est une « table de correspondance » tenue à côté, comme une `Map<Problem, Object>` en Java plutôt qu'un champ de `Problem`.

La clé d'un problème est le `Problem` de `ortelia-model` lui-même, comparé par égalité : objet, propriété, position, sévérité et genre de règle avec ses paramètres. Deux révisions qui signalent la même règle sur la même propriété du même objet donnent donc la même clé.

### D4. Désigner le document : `"document": "ortelia:problems"` (`ortelia-config`)

`TableWidget` (fichier) gagne `document: Option<String>`. `CheckedTableView` gagne `document`, un énuméré `TableDocument { App, Problems }`, et ses indices (`data`, `class`) se lisent dans le modèle de ce document.

La vérification :
- pour `Problems`, elle vérifie `data` contre le modèle intégré, avec la fonction de chemin des tables, et refuse `receive`, `toolbar`, `contextMenu` et `presentations` ;
- elle refuse toute autre valeur de `document` ;
- la lecture refuse la clé ailleurs que sur `Table`, comme les autres clés propres à un widget.

Nouvelles erreurs de `ConfigError` (`UnknownDocument`, `ProblemsTableKey`), avec leurs messages dans `config.ftl` et leurs exemples. `app.json` passe au format `0.23`.

Alternative écartée : une liste `documents` déclarée dans `app.json`. Elle viendra avec la vue des sources ou l'incrément 18, quand les noms cités deviendront des références.

### D5. Colonnes et textes d'Ortelia (`ortelia-presentation`)

La table des problèmes est construite par `TableView::new`, comme toute table, avec le modèle intégré. N'ayant pas de présentation, ses colonnes sont déduites (D2). Ses libellés ne viennent pas des libellés de l'application, mais d'une source de libellés tirée des catalogues d'Ortelia (`ui.ftl`) :
- les en-têtes `Problem.severity`, `Problem.message`… ;
- les littéraux `Severity.ERROR`…, rendus `✖ Erreur`, `⚠ Avertissement`, `ℹ Information`.

Cette source passe par la même interface que `LabelLookup`, et `TableView::relabel` la reprend au changement de langue.

Le texte d'une sévérité contient son symbole. Le filtre, qui cherche dans les textes affichés, trouve donc `avertissement`. Le tri, lui, se fait sur la valeur et non sur le texte.

Les colonnes ne sont pas configurables dans `app.json` dans ce changement (voir la proposition, « Hors périmètre »).

### D6. Reconstruction : un document neuf à chaque fois (`ortelia-presentation`, `ortelia-model`)

La reconstruction se déclenche quand la révision validée change ou quand la langue change, et seulement si une vue désigne le document. Elle fait trois choses :
1. Elle rend les textes de chaque problème :
   - le message, par `validation::message` ;
   - le libellé de l'objet, par `ObjectLabels` du jeu par défaut, comme la boîte des problèmes ;
   - les libellés des propriétés, par `validation::feature_label` ;
   - le libellé du conteneur, par `ObjectLabels`.

   Les messages sont rendus par un cache, indexé par le message (identifiant et paramètres) : 100 000 valeurs obligatoires absentes donnent le même texte, rendu une fois par Fluent.
2. Elle construit la liste par le constructeur de fragments, comme la lecture d'une source. Elle la greffe dans un `Document` neuf, en une transaction.
3. Elle garde les cibles et les clés (D3).

Le document est neuf à chaque fois, parce que le Store ne réutilise jamais un identifiant : un document dont on remplacerait la liste à chaque révision grossirait pendant toute la session. La table, elle, reconnaît un nouveau contenu à un changement de révision (`TableView::prepare`). Le document neuf reprend donc la révision du précédent plus un. Cela demande un constructeur de `Document` à révision de départ donnée, dans `ortelia-model`, sans effet sur le document de l'application.

### D7. Sélection gardée et reconstruction silencieuse (`ortelia-presentation`)

Avant de remplacer le document, la présentation lit les clés de la sélection, de la ligne d'ancrage et de la ligne courante de chaque table des problèmes. Après la reconstruction, elle les retrouve par leurs clés dans le nouveau document et remplace la sélection de la table, sans événement (`TableView::remap`). Une clé absente quitte la sélection.

`prepare` vient ensuite et ne trouve plus d'objet disparu. La présentation jette de toute façon l'événement qu'une table des problèmes rendrait à la préparation : une reconstruction n'envoie jamais rien (spécification `problems-view`, « Reconstruction sans envoi »).

### D8. Envoyer les objets fautifs (`ortelia-presentation`)

Quand une intention change la sélection d'une table des problèmes, la présentation traduit l'événement de la table avant de le publier. Les problèmes sont remplacés par leurs cibles (D3), dans l'ordre de la liste, sans doublon. Le broker ne change pas, et ses événements ne portent toujours que des objets du document de l'application.

### D9. Suivre la sélection dans l'arbre (`ortelia-config`, `ortelia-presentation`, `ortelia-ui-egui`)

- **Configuration.** `TreeWidget` gagne `follow_selection: Option<bool>` (clé `followSelection`), et `CheckedTree` aussi. Un arbre qui déclare la clé sans `receive` est une erreur (`ConfigError::FollowWithoutReceive`) : un bouton qui ne ferait jamais rien serait trompeur.
- **Présentation.** `TreeView` garde `follow: Option<bool>`. `TreeIntent::ToggleFollow` le bascule, sans toucher à la sélection ni rien envoyer. `receive`, quand le suivi est actif :
  1. remplace chaque objet que `can_show` refuse par son plus proche ancêtre accepté (en remontant `Store::container`) ; un objet sans ancêtre accepté est écarté ;
  2. retire les doublons, dans l'ordre reçu ;
  3. ajoute aux nœuds dépliés les ancêtres de chaque objet retenu, jusqu'au nœud de départ ;
  4. remplace la sélection ; le premier objet devient la ligne d'ancrage et la ligne courante ;
  5. incrémente `cursor_moves`, que l'interface lit déjà pour défiler une fois jusqu'à la ligne courante.

  Les lignes visibles sont recalculées puisque les nœuds dépliés ont changé. `receive` ne rend toujours rien : la règle « pas de renvoi » du broker tient. `TreeRef::follow()` donne l'état du bouton à l'interface.
- **État de session.** `SessionFile` gagne `trees`, une liste de `{ "view": …, "followSelection": … }`, écrite pour les arbres qui déclarent la clé et restaurée si la vue est toujours un arbre qui la déclare (module `session`).
- **Interface (egui 0.37.0).** Le module `tree` dessine, au-dessus des lignes, une ligne qui porte le bouton, aligné à droite. C'est un `Button::selectable(actif, Image)`, vérifié dans les sources d'egui 0.37.0 : `selected` expose l'état à AccessKit (`Toggled`), que les tests lisent. Il est nommé par `Response::accessible_name`, avec la même infobulle (`on_hover_text`). Son icône est un SVG dessiné pour Ortelia, `crates/ortelia-ui-egui/icons/follow.svg`, inclus par `include_bytes!` et enregistré sous `bytes://ortelia/builtin/follow.svg`, comme les marques de sévérité. Le clic émet `ToggleFollow`.

### D10. Formulaire : un objet montré en ligne est montré par son ancêtre (`ortelia-presentation`)

À la réception d'un objet, `FormView` remonte ses ancêtres, du plus proche au plus lointain. Pour chacun, il prend le formulaire que la vue montrerait pour lui (même résolution que pour un objet montré) et parcourt les lignes de ses champs de contenu avec le parcours existant de `form::content`. Le premier ancêtre dont les lignes contiennent l'objet le remplace, et la règle reprend depuis lui.

Le coût est celui d'un parcours de contenu par ancêtre, à chaque réception seulement. La règle se lit dans la configuration des formulaires : rien n'est propre à l'éditeur. Dans l'éditeur, une condition est montrée par sa contrainte, comme l'arbre la sélectionne (D9).

### D11. Éditeur de modèles (`examples/model-editor/app.json`)

- Un split `ecran`, vertical, de parts 75 et 25 :
  - en haut, le split `general` existant ;
  - en bas, la vue `problemes` : `{ "_type_": "Table", "document": "ortelia:problems", "data": "/problems", "send": "selection" }`.
- L'arbre reçoit `selection` et déclare `"followSelection": true`. Il envoie et reçoit le même canal, comme l'arbre de l'annuaire : le broker n'envoie pas un événement à son émetteur.
- Les captures de l'éditeur sont refaites, puisque la fenêtre change.

### D12. Mesure (`ortelia-presentation`, exemple `table-bench`)

`table-bench` vide le `nom` de chaque personne par une transaction, revalide, puis mesure la reconstruction du document des problèmes : 100 000 problèmes, seuil de 200 ms. Il mesure aussi la préparation de la table qui le montre.

## Risks / Trade-offs

- **[Coût de la reconstruction pour 100 000 problèmes]** → messages rendus une fois par message distinct, fragment construit sans journal objet par objet, et mesure dans `table-bench` avec seuil. Si le seuil n'est pas tenu, on ne reconstruit que si une vue des problèmes est montrée : à décider sur mesure.
- **[Deux documents, deux espaces d'`ObjectId`]** → un identifiant du document des problèmes ne sort jamais du module `problems` et de sa table : l'événement est traduit avant le broker (D8), et la table ne reçoit rien (D4).
- **[Un document neuf remet à zéro les identifiants du Store]** → la sélection est remappée par clé avant toute préparation (D7). Une table des problèmes ne garde aucun `ObjectId` d'une reconstruction à l'autre sans ce remappage.
- **[Libellés de colonnes fixés par Ortelia]** → assumé jusqu'à l'incrément 18 : la présentation d'Ortelia deviendra un défaut remplaçable.
- **[Arbre qui déplie de lui-même]** → seulement si l'application déclare `followSelection` et que l'utilisateur laisse le bouton actif. Sinon, rien ne change.
- **[Formulaire qui montre un ancêtre]** → le changement d'objet montré passe par le même chemin qu'une sélection. La boîte « Modifications non appliquées » protège donc une copie de travail modifiée.
- **[Captures de l'éditeur]** → toutes les captures de l'éditeur changent de disposition. Elles sont regardées une à une avant d'être versionnées.
