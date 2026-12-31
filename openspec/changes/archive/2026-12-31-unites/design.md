# Conception

## Context

L'unité d'un attribut (`Attribute::unit`) n'est lue que par `with_unit`, qui l'ajoute au libellé. Toute valeur affichée ou saisie passe par `ValueFormat` (`ortelia-presentation`), construit avec les libellés de la langue et reconstruit quand elle change (`relabel`). L'entrée de menu `Languages` et la langue de l'état de session donnent le modèle à suivre pour un choix de l'utilisateur.

## Goals / Non-Goals

**Goals :** changer d'unité sans toucher aux données ; une seule règle de conversion pour l'affichage, la saisie, les filtres et le CSV ; aucun coût pour une application sans unité.

**Non-Goals :** un calcul entre grandeurs (vitesse = distance / durée) ; une unité par champ.

## Decisions

1. **Le catalogue est un fichier JSON embarqué** (`ortelia-config/builtin/units.json`), de la même forme que la clé `units.quantities` d'une application. Le même texte sert de source en lecture seule à l'application de design : la boîte de choix montre donc exactement ce que la conversion connaît. Le nom d'une grandeur y est un énuméré (`KnownQuantity`), dont les libellés sont traduits.
2. **Conversion affine vers une unité de référence** : `référence = valeur × factor + offset`. Avec un facteur strictement positif, l'ordre est conservé : tris et filtres travaillent sur les valeurs brutes.
3. **L'unité désigne sa grandeur.** Un nom d'unité est unique dans tout le catalogue, si bien qu'un attribut n'a pas à dire « température » en plus de `degC`. Une unité inconnue reste un simple texte, comme avant.
4. **Une application étend une grandeur en la redéclarant** : une grandeur du même nom qu'une grandeur d'Ortelia lui ajoute ses unités, exprimées dans la même référence. Ajouter `ft` aux distances ne demande pas de tout récrire.
5. **`units` est facultative**, contrairement à `styles` : le menu suffit à la plupart des applications.
6. **Une unité affichée par grandeur.** Sans choix ni déclaration, chaque attribut garde l'unité du modèle : une application existante ne change pas, au symbole près (`°C` au lieu de `degC`). Le menu propose toujours d'y revenir.
7. **L'entrée s'appelle `UnitMenus`**, car elle se déploie en plusieurs sous-menus, un par grandeur qu'utilise le modèle. `Units` est le nom de la section dans `ortelia:app`.
8. **La conversion est une donnée de `ValueFormat`** (`Option<Conversion>`) : `LabelLookup` la fournit avec les libellés, et changer d'unité repasse par `relabel`, comme changer de langue. Le filtre sur les libellés de conteneurs, que seul un changement de langue invalide, est gardé.
9. **Arrondi.** Une valeur convertie s'affiche avec six chiffres significatifs, sans jamais arrondir sa partie entière : `0,7` rad ne doit pas donner seize décimales. Une valeur saisie est enregistrée avec douze chiffres significatifs, ce qui efface le bruit du calcul binaire (`36,6 °C` → `309,75 K`). Sans conversion, rien n'est arrondi. Le nombre de décimales se réglera avec le champ, dans un changement suivant.
10. **Un texte inchangé n'est pas relu** : c'est déjà la règle des champs. Entrer dans un champ converti puis en sortir ne change donc jamais la valeur.
11. **Attribut entier** : il s'affiche avec des décimales une fois converti, et la saisie est arrondie à l'entier le plus proche dans l'unité du modèle. Refuser `1,2345` km pour une altitude entière serait incompréhensible.
12. **Bornes d'un filtre** : une borne de six chiffres, saisie dans une autre unité, inclut toutes les valeurs affichées comme elle, comme une date sans heure inclut toute sa journée. Sinon, recopier le maximum affiché écarterait sa ligne. Une borne plus courte n'est pas un nombre arrondi : `1,2` km vaut 1200 m.
13. **Ce qui ne se convertit pas** : les libellés d'objets (un gabarit peut contenir l'unité en toutes lettres), les exports JSON et XML, les conditions, les contraintes et leurs messages. Les messages d'Ortelia sur `min` et `max` sont convertis.
14. **Réponse `Identifier` d'un sélecteur** : la réponse `Path` donnerait `temperature.degC`. L'identifiant seul est une option générale, utile dès que les noms sont uniques.
15. **Une colonne à plusieurs unités** : quand les classes d'une colonne partagée ont des unités différentes dans le modèle, et qu'une seule est affichée, le tri et les bornes comparent les nombres convertis. Dans les autres cas, ils comparent les valeurs du modèle, sans rien convertir : l'ordre est le même, et 100 000 lignes se trient aussi vite.

## Risks / Trade-offs

- [Une grandeur a une seule unité affichée : choisir « km » met aussi en kilomètres un mât de 10 m] → l'entrée « Celle du modèle » ; l'unité par champ arrive dans un changement suivant.
- [Six chiffres peuvent cacher la fin d'une valeur] → la valeur enregistrée est intacte ; l'info-bulle de la valeur d'origine viendra avec les réglages d'un champ.
- [Une unité mal orthographiée ne se convertit pas, sans erreur] → le choix dans un arbre l'évite ; la refuser interdirait les unités qu'Ortelia ne connaît pas.
