# Conception : un seul nœud pour les icônes, avec leur table

## Context

Un nœud de l'arbre est un objet du document. Les icônes sont les objets de la liste `Application.icons`, donc autant de nœuds. L'incrément 20 a réglé le même cas pour les libellés (D271) : `labels` est devenu un objet, dont le formulaire montre des contenus en table (widget `ContentTable`).

Ce qui existe et sert tel quel :
- le contenu en table : ajout, suppression, tri par les en-têtes, filtre, saisie dans les cellules, brouillon appliqué en gardant les références vers ses objets (`Edit::apply_drafts`) ;
- le bouton `…` d'une cellule, et la boîte d'images d'un champ texte, qui y écrit un chemin ;
- l'image d'une icône de la configuration (`IconSection.image`, D308), montrée dans l'arbre, les listes et le bandeau ;
- la ligne d'un objet reçu, montrée quand on clique sur son problème.

Il manque l'image dans la table. `ObjectIcons::icon` la calcule pour un objet du document ; une ligne modifiée est un objet du brouillon, qui a son propre Store et n'appartient à aucune source.

## Goals / Non-Goals

**Goals:**
- Un seul nœud, toujours présent, et une table qui montre les images.
- Rien de propre aux icônes dans le code : une option d'un contenu en table et une règle de la boîte d'images, valables pour toute application.

**Non-Goals:**
- Voir « Hors périmètre » de la proposition.

## Decisions

### D334. `icons` devient un objet obligatoire

```json
"icons": { "items": [ { "id": "personne", "file": "icons/personne.svg" } ] }
```

`IconsDef { items: Vec<IconDef> }` dans `ortelia-config`, classe `Icons` (référence `items`) dans `app.model.json`. La clé `icons` est obligatoire et `items` facultative : une application sans icône écrit `"icons": {}`, comme elle écrit déjà `"window": {}`. Le nœud existe donc toujours, et la boîte d'images trouve toujours la liste où déclarer une icône. Les positions des erreurs deviennent `icons.items[2].file`.

*Alternatives écartées :*
- `icons` facultatif : dans une application neuve, le nœud manquerait, et choisir une image devrait créer aussi l'objet qui tient la liste ;
- un nœud de regroupement calculé par l'arbre : ce serait un nœud sans objet, que ni la sélection, ni le formulaire, ni les problèmes ne savent désigner ;
- la table dans le formulaire d'« Application » : il n'y aurait pas de nœud « Icônes ».

### D335. La liste n'a pas d'ordre

`items` est déclarée `ordered: false`, comme celle des libellés : l'ordre des icônes n'a pas de sens. La table n'a donc ni « Monter » ni « Descendre », et ses en-têtes trient.

### D336. L'icône d'une ligne est une option du widget `ContentTable`

`ContentTableDef.object_icon` (`"objectIcon": true`, faux par défaut) : chaque ligne commence par l'icône de son objet, celle que donne sa présentation dans le jeu du formulaire. Le nom reprend celui du genre `ObjectIcon` d'une colonne (D324).

*Alternatives écartées :* montrer l'icône d'office dès que la classe en a une (les tables des colonnes, des langues et des libellés changeraient d'aspect sans rien déclarer) ; reprendre les deux genres d'icône d'une colonne de table (un contenu en table n'a pas de colonnes déclarées : ce sont les champs du formulaire).

### D337. L'icône est calculée sur la copie, le dossier vient du document

`FormRef::row_icons(cell)` donne, pour un dessin de la table, un `RowIcons` qui calcule l'icône de l'objet d'une ligne dans son Store : celui du document, ou celui du brouillon si le contenu est modifié. L'image suit donc le fichier avant Appliquer. L'interface ne la demande que pour les lignes visibles, comme pour l'arbre. Une condition `Unique`, qui compare une ligne aux autres, compte ces valeurs une seule fois par dessin, et non une fois par ligne.

Le dossier d'où part le chemin ne peut pas venir d'un objet du brouillon. `Images::of` reçoit donc le dossier de l'appelant : pour une ligne, celui de la source qui tient la liste montrée (`AppContext::folder_in`) ; ailleurs, celui de l'objet, comme aujourd'hui.

Dans un brouillon, une référence vers un objet du dehors est gardée par son nom, sans lien : une condition d'icône qui la traverse y serait sans valeur, et toutes les lignes de la table changeraient d'icône dès la première frappe. Une icône qui dépend d'un objet désigné (`ObjectIcons::follows_links`) reste donc celle du document jusqu'à Appliquer. Le cas ne se présente pas pour les icônes, dont la section n'a pas de condition.

Pendant la frappe d'un chemin, la table ne montre que les images déjà lues (`Images::already_read`) : chaque début du chemin serait sinon cherché sur le disque, puis revérifié à chaque retour du focus. Le fichier est lu quand on quitte le champ.

### D338. Une colonne à part, sans en-tête

L'icône a sa propre colonne, la première, de largeur fixe : ni en-tête, ni tri, ni redimensionnement, ni arrêt de Tab. Un clic y sélectionne la ligne. Une ligne sans icône y laisse la place vide. L'image a la taille de l'arbre (16 points), celle où elle servira ; la boîte d'images la montre en plus grand. Dans la cellule de la première donnée, elle bougerait avec les colonnes et gênerait la saisie.

### D339. Un fichier choisi nomme une icône sans nom

Quand la boîte d'images écrit un chemin dans l'attribut `file` de son sélecteur, pour un objet de sa classe dont l'identifiant est vide, elle donne aussi l'identifiant, par la règle de l'icône déclarée depuis une référence (D305) : nom du fichier, points remplacés, numéro s'il est pris. Les noms pris suivent la règle du document (`Store::is_name_taken`), appliquée aussi à la copie de travail (`Draft::is_name_taken`), sauf le nom que l'objet a lui-même dans le document : une icône dont on efface l'identifiant le retrouve. Un identifiant déjà saisi n'est jamais changé.

« Ajouter », `…`, « Choisir » suffit ainsi à déclarer une icône.

### D340. L'application de design

- `Application` garde ses enfants dans le même ordre ; `icons` y est maintenant une référence simple.
- Présentation d'`Icons` : icône `icone`, arbre sans enfant, formulaire d'un seul champ, `items` en `ContentTable` avec `filter` et `objectIcon`.
- Présentation d'`Icon` : inchangée (gabarit, sélecteur du fichier, image), car les listes et les boîtes la montrent encore.
- Sélecteur `icone` : liste `/application/icons/items`.
- L'action `nouvelle-icone` et son libellé disparaissent. `nouvelles-icones` (« Icônes de l'application ») crée l'objet `Icons`, au cas où son nœud a été supprimé, comme `nouveaux-libelles`.

## Risks / Trade-offs

- [`icons` obligatoire alourdit une application écrite à la main] → une clé vide, comme `window` ; l'erreur de lecture cite la clé qui manque, et la fenêtre de design répare le fichier.
- [Supprimer dans la table une icône encore citée ne prévient pas] → après Appliquer, chaque section qui la cite est en erreur avec son nom, comme pour un texte retiré de la table des libellés ; Enregistrer ouvre alors la boîte « Configuration en erreur ».
- [Beaucoup d'applications d'essai à changer dans les tests] → changement mécanique, dans un script ; la lecture refuse celles qui seraient oubliées.
- [Des captures de référence changent, l'arbre de la fenêtre de design perdant des nœuds] → chaque nouvelle image est regardée avant d'être versionnée.

## Migration Plan

Pas de migration : `app.json` au format 0.36 est refusé. L'annuaire et l'application de design passent au format 0.37.
