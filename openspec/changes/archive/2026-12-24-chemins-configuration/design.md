# Conception : les chemins de la configuration se choisissent et suivent les renommages

## Context

La boîte de choix (module `chooser` de `ortelia-presentation`) parcourt déjà les propriétés d'une classe et rend un chemin pointé. Son objet source vient de la clé `source` : `.`, `..` ou un chemin absolu, toujours relatifs à l'objet montré par le formulaire. Dans `app.json`, la classe d'où part un chemin est désignée par une référence d'un conteneur plus ou moins lointain :

    champ                                        classe de depart
    colonne, tri, champ, libelle, enfant,   -->  Presentation.class
      descripteur, conditions d'une section
    condition d'une classe choisissable     -->  Selectable.class
    condition d'une contrainte              -->  la classe qui la contient
    reference de l'action Create            -->  Create.owner
    data, target                            -->  Application.model.root

Une classe de condition (`Compare`…) n'a qu'un descripteur, commun à tous ces cas. Le typage des conditions (`form::typing`) cherche de son côté le premier objet `Class` parmi les conteneurs : il n'en trouve pas dans la configuration.

## Goals / Non-Goals

**Goals:**

- Un seul mécanisme dit d'où part un chemin, pour la boîte, le typage et le suivi d'un renommage.
- Ce mécanisme est déclaré dans `app.json` : le code ne nomme pas les classes de `ortelia:app`.

**Non-Goals:**

- Remplacer les chemins par des références : ils restent des textes (D229).
- Suivre les noms cités dans un gabarit de libellé.

## Decisions

### D257. Origines d'un sélecteur

`ChooserDef` (`ortelia-config`) : `source` devient facultative, et `origins` est une liste d'objets `{ "class": …, "path": … }`, exclusive de `source`. `ChooserSource` gagne `Origins(Vec<(ClassId, Vec<RefId>)>)`. L'objet source est celui qu'atteint le chemin depuis le premier conteneur, l'objet du champ compris, d'une classe citée. Dans `ortelia:app`, la classe `Origin` décrit une entrée, et le test de conformité au schéma la couvre.

*Alternatives écartées* : étendre la syntaxe de `source` (`^Presentation.class`), que le métamodèle ne saurait pas décrire ; un descripteur par contexte pour les conditions, qui demanderait un jeu de présentations par conteneur.

### D258. Remonter depuis une ligne

L'objet d'une ligne peut être dans un brouillon (`Draft`), un `Store` à part dont la racine tient la place de l'objet qui contient. La remontée suit donc deux étages : dans le brouillon jusqu'à cette racine, puis dans le document depuis l'objet montré. Le chemin est suivi avec la copie de travail : liens modifiés de l'objet montré, et dans un brouillon l'identifiant de la cible, résolu par le document comme à Appliquer. C'est une fonction de `FormRef`, qui remplace `chooser_source`. `.` et `..` gardent leur sens, relatif à l'objet montré.

`shown_classes`, qui prépare les libellés d'un arbre de choix, prend pour départ la classe cible du chemin de chaque origine, ou sa classe sans chemin.

### D259. Réponse `DataPath`

`ChooserResult::DataPath` écrit et relit `/a/b`. La racine y est choisissable si sa classe l'est : `/` est la racine, valeur permise des données d'un arbre et de la branche d'une source. Les autres règles sont celles de `Path`. `fits` l'accepte sur un attribut de type texte.

### D260. Sélecteurs de l'application de design

| Sélecteur | Origine | Choisissable | Champs |
|---|---|---|---|
| les cinq des conditions | `Class` ; `Selectable`, `class` ; `Presentation`, `class` | inchangé | conditions |
| `propriete-montree` | `Presentation`, `class` | attribut, référence non contenante | `Column`, `SortCriterion`, `LabelSection` |
| `propriete` | `Presentation`, `class` | attribut, référence | `Field`, `PropertyDescriptor` |
| `chemin-enfant` | `Presentation`, `class` | référence, à travers les simples | `TreeChild` |
| `contenance` | `Create`, `owner` | référence de contenance | `Create.reference` |
| `donnees-table` | `Application`, `model.root` | contenance multiple | `Table.data` |
| `donnees-arbre` | `Application`, `model.root` | classe, contenance simple | `Tree.data` |
| `branche` | `Application`, `model.root` | classe, contenance | `Source.target` |

Les trois derniers, de réponse `DataPath`, utilisent un nouveau jeu `choix-branche`, qui ne montre que des références et ne descend que par la contenance simple. Une classe déroulée en ligne n'a pas de ligne : accepter `Class` n'y rend choisissable que la racine.

La boîte évite les erreurs courantes ; la vérification reste seule juge (colonne en double, tri hors des colonnes, enfant de l'arbre de la fenêtre limité à un maillon).

Hors des conditions, le champ reste modifiable : le chemin se tape ou se choisit. Dans une condition, il fixe le type de la valeur et l'opérateur : il ne se choisit que dans la boîte, comme aujourd'hui.

### D261. Typage par l'objet source du chemin

La classe de contexte d'une condition est celle que l'analyse a compilée depuis l'objet source du sélecteur de son attribut `path`. Sans sélecteur, l'ancienne règle reste. Elle est calculée par ligne, et non plus une fois par formulaire : les entrées choisissables d'un sélecteur ont chacune leur classe. `typing_class`, que lit aussi le filtre du second chemin d'une comparaison d'attributs, devient une fonction du propriétaire du champ.

### D262. Suivre un renommage

À Appliquer, si l'attribut identifiant de l'objet montré change :

1. avant l'écriture, parcourir le document : pour chaque attribut dont le descripteur cite un sélecteur `Path` ou `DataPath`, trouver l'objet source, puis les objets des segments, par la recherche de la valeur actuelle de la boîte (`find_current`, extraite en fonction) ;
2. garder ceux dont tous les segments sont trouvés et passent par l'objet renommé, hors des sources en lecture seule ;
3. dans la transaction qui écrit l'identifiant, écrire les chemins avec le nouveau.

Un chemin est donc suivi quand la boîte saurait le montrer. Deux limites : un sélecteur de source `.` ou `..` part de l'objet montré par un formulaire, que le parcours ne connaît pas, et un objet renommé dans une ligne de contenu n'est pas l'objet montré ; leurs chemins ne sont pas suivis. Aucun sélecteur de chemin de l'application de design n'est dans le premier cas. Le parcours n'a lieu qu'au changement d'un identifiant, et seulement si l'application a un tel sélecteur ; les classes sans attribut concerné sont écartées par une table préparée à l'ouverture. Le code ne nomme aucune classe du métamodèle : la règle vaut pour toute application.

Une seule transaction : une seule révision, donc une seule vérification, et l'aperçu ne passe jamais par un état en erreur. La source `application` devient modifiée par le journal, comme pour une classe renommée.

*Alternative écartée* : réécrire `AppFile` par l'`ElementMap` de l'aperçu. Elle ne corrigerait pas les contraintes du modèle, et modifierait la configuration derrière le document qui l'édite.

### D263. Format 0.30

`source` facultative, `origins` et `DataPath` : version de `app.json`, de son schéma, du modèle `ortelia:app` et des deux applications du dépôt. Les fichiers de modèle restent au format 0.9.

## Risks / Trade-offs

- [Renommer vers un nom déjà pris changerait le sens d'un chemin] → un tel renommage n'est pas suivi, ni celui qui corrige le doublon : les chemins gardent leur texte, en erreur s'il ne désigne plus rien.
- [Le parcours coûte à chaque renommage sur une grande configuration] → mesuré sur l'application de design, la plus grande du dépôt (2 395 objets) : environ 0,1 ms, pour un seuil de 20 ms.
- [Un gabarit `{prenom}` reste faux] → l'erreur est déjà signalée sur le libellé ; prévu avec les libellés, incrément 20.
- [Une colonne renommée perd la largeur réglée à la souris] → elle reprend la largeur déclarée : l'état de session désigne une colonne par son chemin.

## Migration Plan

Pas de migration : `formatVersion` passe à `0.30` à la main, comme pour les formats précédents.

## Open Questions

Aucune.
