# Conception : un nœud, un formulaire et une table pour les langues et les libellés

## Context

Un champ de contenu montre les objets d'une référence de contenance, en lignes ou en table (`ContentTable`, D237). La table demande aujourd'hui une seule classe, sans contenu, et dessine toutes ses lignes. Au premier changement, le contenu est copié dans un brouillon (`Draft`, un par référence), dont les liens sont gardés par nom ; Appliquer remplace la branche du document par le brouillon (D121 à D125).

Deux faits comptent ici :

- Un objet remplacé perd son identité : une référence qui le désignait devient non résolue, puis se résout de nouveau par son nom. Un objet désigné et renommé dans un contenu casserait donc ceux qui le citent. C'est pourquoi tout objet désigné a jusqu'ici son nœud dans l'arbre.
- Les textes d'un libellé sont des objets contenus (`LabelText` : `lang`, `text`), pas des attributs : une colonne par langue n'est pas une colonne ordinaire.

## Goals / Non-Goals

**Goals:**

- Obtenir la table des libellés par des mécanismes génériques, déclarés dans la configuration de l'application de design, sans code propre aux libellés.
- Garder la règle de la copie de travail : rien ne change avant Appliquer.

**Non-Goals:**

- Éditer dans une table de la fenêtre : elle reste en lecture seule.
- Garder le filtre, le tri ou les largeurs d'un contenu en table dans l'état de session.
- Sélectionner plusieurs lignes d'un contenu en table.

## Decisions

### D271. Un objet pour les langues et les libellés, format 0.31

```json
"labels": {
  "languages": [ { "code": "fr" }, { "code": "en" } ],
  "items": [ { "_type_": "TextLabel", "key": "annuaire-titre", "texts": [ … ] } ]
}
```

Un nœud de l'arbre montre un objet, et un formulaire les contenus de cet objet : regrouper les deux listes donne le nœud et le formulaire demandés sans règle nouvelle. `labels` et `languages` sont obligatoires, `items` est facultative. Dans `ortelia:app`, la classe `Labels` est contenue par `Application.labels`, première de ses références ; `Labels.items` est déclarée `ordered: false`, l'ordre des libellés n'ayant pas de sens : ses lignes n'ont donc pas de boutons pour monter et descendre. `CheckedApp` ne change pas : ses langues et ses libellés sont déjà à part.

*Alternative écartée* : un nœud fabriqué par l'arbre, sans objet derrière lui. Il faudrait lui donner un formulaire, une sélection et une position d'erreur propres.

### D272. `ContentTable` de plusieurs classes

Les colonnes sont celles des formulaires des classes concrètes acceptées, dans l'ordre du modèle. Deux champs partagent une colonne s'ils montrent la même propriété, ou s'ils déclarent la même clé `label`. Ainsi `ElementLabel.element` et `TextLabel.key`, de même clé, forment la colonne « Libellé », et `texts`, hérité de `Label`, n'en donne qu'un jeu. On compare la clé, non le texte rendu : les colonnes ne dépendent pas de la langue. Une cellule sans champ pour la classe de la ligne reste vide, comme celle d'un champ masqué.

La vérification des formulaires des lignes vient après celle de toutes les présentations : le formulaire d'une classe peut être déclaré après la table, ou hérité.

*Alternative écartée* : des colonnes déclarées dans le widget, chacune avec la liste de ses champs. Elles répéteraient ce que disent déjà les formulaires.

### D273. `ContentColumns` : une colonne par objet désigné

`{ "_type_": "ContentColumns", "by": "lang", "value": "text" }`, sur un champ de contenu dont les objets sont d'une seule classe : `by` est une référence simple non contenante de cette classe, `value` un de ses attributs. Dans une table, le champ donne une colonne par objet que `by` peut désigner, pris dans le document et dans son ordre, d'en-tête son libellé. La cellule montre `value` de l'objet du contenu qui le désigne, dans le widget par défaut de l'attribut.

Les colonnes viennent du **document**, non de la copie de travail : une langue ajoutée a sa colonne après Appliquer. Suivre la copie demanderait de nommer une cible qui n'a pas encore d'identifiant. De même, un objet du document que son nom ne désigne pas seul (code vide ou en double, déjà signalé par la validation) n'a pas de colonne : un brouillon garde ses cibles par leur nom.

Hors d'une table, le contenu se montre en lignes, comme pour `ContentTable`. `by` et `value` se saisissent au clavier dans la fenêtre de design : leur classe de départ est celle que désigne le chemin du champ, qu'un sélecteur ne sait pas prendre pour origine.

### D274. Saisie dans une cellule

Une cellule peut n'avoir pas encore d'objet. Une intention `FormIntent::Owned` nomme la ligne, le contenu, l'objet de la colonne et l'intention du champ qu'elle enveloppe. À la première frappe, la présentation crée l'objet dans le brouillon, avec son lien, puis traite la saisie comme celle d'une ligne. Quand on quitte une cellule vidée, son objet est retiré : pas de texte vide dans `app.json`. Les identifiants d'egui viennent de l'objet de la ligne, nommé par celui du document dont il est la copie (`RowLine::key`), et de la colonne : le focus et le curseur restent quand le contenu est copié ou que l'objet apparaît, et Ctrl+Z ne rend jamais le texte d'une autre ligne qu'un filtre a mise à la même place.

Un objet sans colonne (référence vide ou non résolue, ou second objet d'une même colonne) ne se voit pas : ses problèmes vont sur sa ligne.

### D275. Appliquer garde les références

`Edit::apply_drafts` (`ortelia-model`) remplace la suite de `replace` faite par la présentation, pour tous les brouillons d'un formulaire à la fois :

1. résoudre les noms des liens de chaque brouillon contre le document, avant tout changement ;
2. relever les références du document qui désignent un objet copié (`Store::referrers`) ;
3. remplacer chaque branche ;
4. refaire ces liens vers la copie de chaque objet : le brouillon connaît la copie de chaque original, et `absorb` décale tous les identifiants d'une même valeur.

Un lien vers un objet retiré, ou dont l'identifiant a été effacé, reste non résolu, avec l'identifiant qu'il avait, comme pour une suppression : redonner cet identifiant refait le lien. Une langue renommée dans un brouillon garde donc les textes d'un autre brouillon, et une clé renommée garde les actions qui la citent. Les liens refaits ne sont pas des changements du journal ; une source dont un nom écrit change devient modifiée par la règle existante (`object-references`).

*Alternative écartée* : modifier les objets du document sur place, par comparaison avec le brouillon. Le journal serait plus fin, mais il faudrait comparer l'ordre, les classes et les contenus à toute profondeur.

### D276. Objet d'une colonne retiré

À Appliquer, si un brouillon a perdu un objet que représente une colonne d'un autre contenu du même formulaire, les objets de cette colonne sont retirés dans la même transaction, que leur contenu ait un brouillon ou non. Si un objet ajouté dans le même brouillon porte l'identifiant de l'objet retiré, rien n'est retiré : l'utilisateur a remis ce qu'il avait enlevé, et la fin de la transaction lie les textes au nouvel objet. C'est une règle de `ContentColumns`, non des langues. Une langue retirée hors de ce formulaire n'est pas concernée : la règle de la suppression d'une cible s'applique.

### D277. Filtre

`"filter": true` sur `ContentTable` ajoute au-dessus de la table un champ de filtre, de même règle que celui d'une table (`table-view`, module `fold`). Le filtre est un état de la vue, hors de la copie de travail ; il s'efface quand un autre objet est montré. Les lignes gardées sont calculées quand le texte du filtre change, et une ligne modifiée ensuite reste montrée : elle ne disparaît pas pendant la frappe. Ajouter une ligne efface le filtre. Il est sur la ligne des boutons (D282), avec le nombre de lignes montrées, `3 / 21`.

### D278. Une vraie table, qui défile seule

Un contenu en table est dessiné par `egui_extras::TableBuilder`, comme la table de la fenêtre : une ligne sur deux teintée, colonnes séparées et redimensionnables, en-têtes fixes, seules les lignes visibles dessinées. Elle occupe toute la largeur du formulaire, sur sa propre rangée de la grille, son libellé sur la ligne de ses boutons.

- **Hauteur** : celle de ses lignes si elle tient dans ce qui reste du formulaire visible sous son bord haut ; sinon cette place, et elle défile seule. Au moins une dizaine de lignes : dans une vue très basse, le formulaire défile aussi.
- **Largeurs** : chaque colonne a une largeur naturelle, celle de son en-tête et de ses valeurs, bornée. Trop larges, les colonnes se rapprochent toutes de leur largeur minimale en proportion ; trop étroites, elles s'élargissent jusqu'à une borne. Une largeur changée à la souris devient la largeur naturelle. Elles sont mesurées une fois par objet montré et par jeu de colonnes : taper ne mesure rien.
- **Cellule au repos** : le widget est toujours là, sans cadre ni fond ; le cadre vient avec la saisie. Un clic dans un texte ouvre donc la saisie à l'endroit du clic, sans passer par un mode d'édition.

Une saisie en cours hors de la zone visible n'est plus dessinée et perd le focus ; sa valeur est dans la copie de travail.

*Alternative écartée* (dessinée d'abord, puis refusée au test) : les champs du formulaire alignés en colonnes et défilant avec lui. On lisait une liste de champs, non une table ; la dernière colonne était coupée.

### D279. Ligne d'un objet reçu

Quand le formulaire remplace un objet reçu par l'ancêtre qui le montre en ligne, il garde l'objet et augmente un compteur ; l'interface fait défiler la table jusqu'à sa ligne, qui devient la ligne sélectionnée. Un filtre qui la cacherait est effacé. Sans cela, cliquer un problème montrerait une table de 400 lignes sans dire laquelle.

### D280. Application de design

Présentation de `Labels` : libellé et icône du nœud, arbre sans enfant, formulaire de deux champs, `languages` (`ContentTable`) et `items` (`ContentTable` avec `filter`). Les formulaires de `ElementLabel` et de `TextLabel` ont `texts` en `ContentColumns` ; la classe facultative d'un `ElementLabel` vient en dernier, sous « Classe ». Les deux classes de libellé s'appellent « Élément » et « Texte », pour les boutons `+ Élément` et `+ Texte`. Le libellé d'une langue devient son code, qui sert d'en-tête. Les actions qui créaient une langue ou un libellé disparaissent, avec leur sous-menu ; une action crée l'objet « Libellés » s'il manque.

### D281. Cible aux noms qualifiés nommée par son nom

Les attributs, les références et les littéraux ont des noms qualifiés (`qualified`). Leur libellé dans l'arbre, `Attribut nom : String`, suffit sous le nœud de leur classe, mais pas dans une liste : l'annuaire aurait plusieurs lignes `Attribut nom : String` sans dire de quelle classe. La liste d'une référence, et l'en-tête d'une colonne, montrent donc le nom que la référence écrit, `Personne.nom`. Une classe garde son libellé, `Classe : Personne`.

*Alternative écartée* : changer le gabarit de libellé d'un attribut. L'arbre répéterait le nom de la classe sur chaque ligne.

### D282. Ligne sélectionnée et boutons au-dessus

Une table a une ligne sélectionnée au plus : celle où l'on clique ou qui prend le focus, celle qu'on ajoute, celle d'un objet reçu. Ses boutons sont au-dessus, sur une ligne : un `+` par classe acceptée, Supprimer et, pour une liste ordonnée, Monter et Descendre ; les trois derniers agissent sur la ligne sélectionnée. Les lignes n'ont plus de boutons.

La sélection, le filtre et le tri d'une table sont un seul état de la vue (`TableState`), hors de la copie de travail : les changer n'active pas Appliquer, et reste possible dans une source en lecture seule. Une ligne y est nommée par `RowLine::key`, que la copie du contenu ne change pas ; Appliquer remplace les objets, et l'état les retrouve par leur place. Supprimer sélectionne la ligne suivante, sinon la précédente. Une ligne cachée par le filtre n'est plus sélectionnée : Supprimer ne retire jamais une ligne qu'on ne voit pas.

La présentation donne les boutons, leur état et leurs intentions (`FormRef::table_buttons`).

*Alternative écartée* : la sélection de la table de la fenêtre (module `selection`), à plusieurs lignes et aux événements du broker. Elle désigne des objets du document, et non ceux d'une copie de travail.

### D283. Tri par les en-têtes

Un clic sur un en-tête trie la table par cette colonne : croissant, décroissant, puis l'ordre du document. Seulement pour une référence sans ordre (`ordered: false`) : l'ordre d'une liste ordonnée compte, et Monter ou Descendre n'aurait pas de sens dans un autre. Le tri ne change que l'affichage, jamais l'ordre dans `app.json`.

L'ordre est calculé au clic, comme les lignes d'un filtre quand son texte change : une ligne que l'on modifie ne saute pas ailleurs pendant la frappe. Il suit la règle de la table de la fenêtre : textes sans casse ni accent, valeurs absentes en dernier dans les deux sens, stable. Une ligne ajoutée, sans valeur, est donc la dernière.

### D284. Tab d'une cellule à la suivante

Tab suit l'ordre des widgets, donc des cellules, ligne après ligne : c'est la règle d'egui. Trois précautions suffisent. La cellule qui prend le focus au clavier fait défiler la table pour montrer aussi les lignes voisines : la suivante est toujours dessinée, donc atteinte. Le bouton `…` ou celui du calendrier d'une cellule que l'on peut saisir ne prend pas le focus : Tab irait sinon deux fois dans la même cellule. Une liste cliquée prend le focus, pour que Tab parte d'elle.

*Alternative écartée* : calculer la cellule suivante dans la présentation. Elle referait ce qu'egui fait déjà.

## Risks / Trade-offs

- [Toutes les configurations changent de forme] → les fichiers du dépôt et des tests sont convertis par un script, relu ; un ancien fichier est refusé par sa version, avec le message existant.
- [`ContentColumns` sur une classe aux très nombreux objets donnerait autant de colonnes] → usage à la charge de qui le déclare ; rien n'est calculé hors d'une table.
- [Le premier changement copie tous les libellés] → quelques centaines d'objets ; mesuré sur les 434 libellés de l'application de design, en release dans WSL2, deux images comprises : montrer le formulaire 16 ms, un caractère tapé dans une cellule 2 ms, un caractère du filtre 3 ms, Appliquer 6 ms.
- [Une table dans un formulaire qui défile fait deux zones de défilement] → la table tient dans la partie visible du formulaire, qui n'a alors rien à faire défiler ; la molette passe au formulaire au bout de la table.
- [Supprimer une ligne ne demande pas confirmation, même si le texte est utilisé] → comme pour tout contenu ; Annuler le ramène, et après Appliquer chaque élément qui le citait est en erreur.

## Migration Plan

Pas de migration automatique. Pour une copie existante : `formatVersion` à `0.31`, puis `languages` et `labels` réunis dans l'objet `labels` (D271).

## Open Questions

Aucune.
