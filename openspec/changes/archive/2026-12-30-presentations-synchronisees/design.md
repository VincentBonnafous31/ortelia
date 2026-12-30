# Conception

## Context

`label_sync.rs` (`ortelia-presentation`) tient déjà les libellés à jour : `Followed` crée un libellé dans la transaction du premier nom, `PendingDeletion` le supprime avec son élément, `create_under` sert à l'import, et `SyncLabels` ouvre une boîte pour ce qui existe déjà.

La table des classes est une table de contenu `rowPer: "class"`. À Appliquer, elle retire tout objet qui ne tient que sa cible (`strip_blank_rows`). L'arbre de design propose « Supprimer » par une action `Delete` sans classe.

## Goals / Non-Goals

**Goals :** une présentation par classe dans le jeu par défaut, sans geste de plus ; aucune modification silencieuse d'un fichier existant.

**Non-Goals :** changer les jeux nommés ; ordonner les présentations.

## Decisions

1. **Même mécanisme que les libellés** (`ortelia-presentation`, nouveau module `presentation_sync`) : `Followed` porte aussi la présentation à créer. Tout se fait dans la transaction du geste.
2. **Le renommage ne demande rien** : une présentation désigne sa classe par un lien, écrit par son nom courant.
3. **Une présentation non résolue qui cite déjà ce nom n'est pas doublée** : son lien se résout avec la transaction, comme pour un libellé.
4. **Suppression avec la classe, annoncée et non listée.** `PendingDeletion` met à part les présentations du jeu par défaut, comme les libellés, et oublie les références tenues par leur contenu. Celles d'un jeu nommé restent dans la liste des références : le jeu n'est pas synchronisé, l'utilisateur décide.
5. **Clé `removable: false` d'un descripteur**, sur la propriété `items` de `Presentations`, plutôt qu'un cas particulier dans le code. Une seule déclaration donne les trois effets voulus : l'action `Delete` ne s'applique pas, la table n'a pas de « Supprimer », et une ligne qui a déjà son objet le garde même vide. Elle est permise sur une référence contenante multiple seulement. L'analogie : une liste dont `remove()` est interdit, mais que son propriétaire peut encore vider.
6. **Supprimer un ancêtre reste permis** : la clé protège les objets de la liste un à un, pas la liste. Les transactions d'Ortelia elles-mêmes (suppression de la classe, boîte de synchronisation) ne passent pas par elle.
7. **Une ligne sans objet n'en crée pas** à Appliquer : seul le bouton le fait. Sinon, cocher une case d'une classe écrirait d'un coup toutes les autres.
8. **Une boîte commune.** L'état, les cases et le dessin de la boîte des libellés deviennent ceux de toute synchronisation (`sync.rs`, types `Sync…`) ; un sujet, libellés ou présentations, donne les écarts et les textes. Les présentations ont trois groupes : manquantes, en trop, et au nom ambigu.
9. **« En trop »** : la classe n'existe pas, ou une présentation précédente la désigne déjà. Sans ce groupe, elles ne pourraient plus être retirées, faute de « Supprimer ». Un nom ambigu forme un troisième groupe, décoché au départ : la classe existe, et ses sections sont peut-être à reprendre. Sans lui, une telle présentation ne se corrigerait plus que dans le fichier.
10. **Les classes** sont celles du modèle édité et des fichiers qu'il importe, sauf les modèles intégrés, abstraites comprises : une classe abstraite donne ses sections à ses sous-classes.
11. **Applicabilité** : comme `SyncLabels`, mais sans demander de langue.

**Alternatives écartées**

- Montrer un nœud pour une classe sans présentation : l'arbre montrerait des objets qui n'existent pas, et ne saurait pas les éditer.
- Compléter les présentations à l'ouverture : le fichier serait modifié sans que l'utilisateur l'ait demandé.
- Une clé `sync` générale entre deux listes : aucun autre besoin ne la demande, et les libellés n'y entreraient pas.

Aucune bibliothèque nouvelle ; la boîte garde `egui::Modal` (egui 0.37.0).

## Risks / Trade-offs

- [`app.json` s'allonge d'une ligne par classe] → une ligne courte, et le fichier dit toutes les classes.
- [Supprimer une classe supprime des réglages longs à refaire] → la boîte de suppression dit combien de présentations partent avec elle.
- [Beaucoup de tests créent une classe et comptent les objets ou les révisions] → la création reste dans la même transaction : seuls les comptes d'objets changent.
