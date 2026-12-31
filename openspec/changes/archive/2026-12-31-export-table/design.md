# Conception

## Context

Une action déclarée est citée par le bandeau ou le menu d'un widget ; `actions::target` dit si elle s'applique et à quoi. Un fichier à écrire est demandé à l'interface par une `FileRequest`, dont la réponse revient plus tard. `TableView` garde ses colonnes, dans leur ordre, et les positions de ses lignes, triées et filtrées. `ortelia-service` écrit déjà les sources en flux, par un fichier temporaire renommé (`write_atomically`).

## Goals / Non-Goals

**Goals :** le fichier dit ce que montre la table ; 100 000 lignes sans copie de toutes les cellules en mémoire ; aucun fichier de l'application abîmé.

**Non-Goals :** un format relu par Ortelia ; une boîte d'options à chaque export.

## Decisions

1. **Trois genres d'action, et non un seul avec une clé `format`** (`ortelia-config`) : seul le CSV a des options. Avec un genre par format, une option qui ne sert à rien ne peut pas s'écrire, et le mode design ne montre que les champs utiles. C'est la règle du format : polymorphisme par `_type_`.
2. **Les options sont dans l'action.** Un poste ou un métier attend toujours le même CSV : le choisir une fois évite une boîte à chaque export. Deux besoins donnent deux actions.
3. **Par défaut, la langue courante** : `;` et la virgule décimale en français, `,` et le point en anglais, comme les tableurs. Les deux options sont indépendantes ; un nombre qui contient le séparateur est mis entre guillemets.
4. **Le CSV montre, le JSON et le XML désignent.** Un tableur est lu par quelqu'un : en-têtes, libellés des littéraux, textes des valeurs décrites. Un programme veut des noms stables, qui ne changent ni avec la langue ni avec une présentation. Seules les dates du CSV ne suivent pas l'affichage : un format comme « 31 déc. 2026 » serait lu comme du texte.
5. **Un objet JSON par ligne, à plat** : les clés sont les noms des colonnes, comme dans l'état de session (`Station.nom` pour un conteneur). `_type_` y est écrit dans le même cas que dans un fichier de données. En XML, le nom de la classe est celui de l'élément.
6. **Les formats s'écrivent dans `ortelia-service::export`**, qui ne connaît ni table ni colonne : il reçoit des noms et un itérateur de lignes, tiré au fil de l'écriture (comme un `Iterator` de Java passé à un `Writer`). La présentation fournit les lignes. Les valeurs JSON passent par la même structure que l'écriture des sources.
7. **Aucune bibliothèque nouvelle** : pour des lignes à plat, il suffit de protéger quelques caractères. `serde_json` 1 écrit le JSON. Lire du CSV ou du XML demanderait une bibliothèque ; ce n'est pas le sujet.
8. **Le fichier est refusé s'il est à l'application** : un export JSON part du même dossier et a la même extension que les sources, et le remplacer perdrait des données. `SaveError` dit laquelle des deux causes, système ou fichier de l'application.
9. **L'export lit la table au moment de la réponse**, après `prepare` : une table cachée par un onglet entre-temps calcule ses lignes, comme pour une suppression.

## Risks / Trade-offs

- [L'écriture se fait dans le fil de l'interface] → comme l'enregistrement ; mesurée sur 100 000 lignes par `table-bench`.
- [Un tableur exécute un texte qui commence par `=`] → les données sont écrites telles quelles : les changer fausserait l'export. Le guide le dit.
- [Le CSV commence par une marque d'ordre des octets, que certains programmes lisent mal] → sans elle, un tableur lit mal les accents, et un programme a le JSON.
