# Proposition : enregistrement des données

## Why

Depuis `edition-formulaire`, on modifie une personne de l'annuaire et la table montre la modification, mais rien ne s'écrit : à la fermeture, tout est perdu. L'incrément 5 de `docs/feuille-de-route-annuaire.md` (« Éditer et enregistrer ») a été découpé en deux changements ; celui-ci est le second. Il remplit la fin du critère « Fini quand » de l'incrément : « on sélectionne une personne, on la modifie, on applique, la table montre la modification, on enregistre ; le fichier relu contient la modification ».

Le Document garde déjà une révision et un journal des transactions (incrément 1), et chaque source retient la révision à laquelle elle a été intégrée : savoir ce qui a changé depuis la lecture ne demande rien de plus. Il manque l'écriture d'un fichier de données, l'indicateur des modifications non enregistrées, et une fermeture qui ne les perd pas sans prévenir.

## What Changes

- **Écriture JSON** (`ortelia-service`), symétrique de la lecture : correspondance identité, une clé par attribut ou par référence de contenance, `_type_` en première clé quand la classe déclarée de la référence a des sous-classes, valeurs dans la forme que la lecture accepte (date `AAAA-MM-JJ`, date-heure RFC 3339 en UTC, nom du littéral). Indenté de deux espaces, une clé par ligne, clés dans l'ordre des attributs puis des références du modèle (classe mère d'abord), attributs sans valeur et listes vides omis. Écrit en flux, sans arbre intermédiaire, par un fichier temporaire du même dossier renommé ensuite. Le fichier relu donne les mêmes objets et les mêmes valeurs.
- **Enregistrer** : menu « Fichier » (avant « Affichage ») avec « Enregistrer » (Ctrl+S) et « Quitter ». Enregistrer écrit chaque source modifiée depuis sa lecture ou son dernier enregistrement, et seulement elles. Une source en échec à l'ouverture n'est jamais écrite : son fichier n'a pas été lu. « Enregistrer » est grisé sans modification.
- **Source lue avec des diagnostics** (attributs obligatoires absents) : écrite sans confirmation ; l'écriture ne perd rien, et les diagnostics restent vrais. Une valeur refusée à la lecture fait échouer toute la source, qui n'est alors jamais écrite.
- **Échec de l'écriture** (dossier en lecture seule, disque plein) : une boîte « Enregistrement impossible » donne le fichier et l'erreur du système, traduite ; le fichier existant est intact, et la source reste modifiée.
- **Indicateur** : le titre de la fenêtre commence par un astérisque tant que le document a des modifications non enregistrées (`*Annuaire`), et le perd après l'enregistrement.
- **Fermeture** : fermer la fenêtre (bouton du système ou « Fichier > Quitter ») avec des modifications non enregistrées ouvre la boîte « Modifications non enregistrées » : **Enregistrer** (puis fermer si l'écriture réussit), **Ne pas enregistrer** (fermer), **Annuler** (rester, comme Échap). Sans modification, la fenêtre se ferme sans question. La copie non appliquée d'un formulaire n'est ni enregistrée ni comptée comme une modification : elle reste abandonnée à la fermeture, comme le prévoit `form-editing`.
- **Journal** : une ligne par source écrite (identifiant, fichier, nombre d'objets), jamais une valeur des données.
- **Textes d'Ortelia** : menu, boîtes et boutons, dans les deux catalogues.
- **Captures** : nouvelle capture de la boîte des modifications non enregistrées ; les références qui montrent la barre de menus sont renouvelées (menu « Fichier »).

Hors périmètre :
- l'enregistrement de la copie non appliquée d'un formulaire (on applique d'abord) ;
- « Enregistrer sous », le choix du fichier, la création d'une source ou d'un fichier qui n'existe pas encore ;
- garder la mise en page, l'ordre des clés ou les valeurs refusées du fichier d'origine ;
- l'annulation et le rétablissement (undo, redo), l'enregistrement automatique, la détection d'un fichier modifié par un autre programme ;
- les autres formats et les correspondances autres que l'identité ;
- l'écriture en tâche de fond (l'interface attend la fin de l'écriture) ;
- l'enregistrement de `app.json` (mode design, plus tard).

## Capabilities

### New Capabilities

- `data-saving` : écriture d'une source JSON (forme du fichier, écriture en flux, fichier temporaire renommé, relecture identique), sources écrites par Enregistrer, source en échec jamais écrite, échec de l'écriture, journal, menu « Fichier ».
- `unsaved-changes` : modifications non enregistrées du document, astérisque du titre de la fenêtre, boîte des modifications non enregistrées à la fermeture.

### Modified Capabilities

- `ui-texts` : textes du menu « Fichier », des boîtes de l'échec de l'écriture et des modifications non enregistrées.
- `ui-snapshots` : capture de la boîte des modifications non enregistrées ; les références qui montrent la barre de menus sont renouvelées, sans changer leurs exigences.

## Impact

- `ortelia-model` : rien de nouveau attendu ; le journal des transactions (`Document::changes_since`) dit ce qui a changé.
- `ortelia-service` : écriture JSON (module `json`, à côté du lecteur), `AppContext::save` d'une source, révision du dernier enregistrement de chaque source, écriture par fichier temporaire mise en commun avec l'état de session.
- `ortelia-presentation` : modifications non enregistrées, titre avec astérisque, intentions Enregistrer et demande de fermeture, deux nouvelles boîtes, menu « Fichier », nouveaux messages dans `locales/{fr,en}/ui.ftl` et l'enum `Message`.
- `ortelia-ui-egui` : menu « Fichier », raccourci Ctrl+S, fermeture interceptée (`ViewportCommand::CancelClose`) ; tests egui_kittest ; captures.
- Aucune nouvelle dépendance (serde_json écrit déjà l'état de session).
- Documents : `CLAUDE.md` (état, enregistrement), `docs/feuille-de-route-annuaire.md` (incrément 5 terminé), `docs/architecture-couches.md` (écriture des données, si une décision s'y ajoute).
