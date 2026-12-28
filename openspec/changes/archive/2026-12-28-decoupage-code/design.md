## Context

Les fichiers les plus longs ont grandi par ajouts successifs. Leur découpage touche environ 25 000 lignes : une relecture ligne à ligne ne suffit pas à garantir que rien n'a changé. Il faut donc une méthode qui déplace sans retaper, et une vérification mécanique.

Modules enfants en Rust : un module voit les éléments privés de ses ancêtres, mais un parent ne voit pas ceux de ses enfants, ni un enfant ceux de ses frères. C'est l'inverse de l'intuition Java, où un `package` partage ses éléments entre toutes ses classes.

## Goals / Non-Goals

**Goals:**
- un fichier par responsabilité, trouvé par son nom ;
- aucune différence de comportement, vérifiée ;
- l'API publique de chaque crate inchangée.

**Non-Goals:**
- réécrire les fonctions longues (`apply`, `dispatch_one`, `compile`) ;
- découper les fichiers de moins de 2 000 lignes.

## Decisions

### Déplacer des éléments entiers, par un outil
Un script lit les éléments de premier niveau et les méthodes d'un fichier (documentation et attributs compris) et les range dans leur nouveau module. Rien n'est retapé. Le script reste hors du dépôt.
*Écarté* : copier à la main, source d'oublis.

### L'état reste dans le module parent
La structure qui porte l'état (`FormView`, `AppState`, `CheckedApp`) reste dans le module parent, et ses `impl` sont répartis entre les enfants : ceux-ci voient ses champs privés sans qu'il faille les ouvrir. Rust permet plusieurs blocs `impl` d'un même type dans des fichiers différents, comme les classes partielles de C#.

Une méthode appelée par un module frère devient `pub(super)`, jamais plus large que nécessaire. Les champs d'`AppState` et d'`OpenedApp` que lisent les autres modules de la présentation deviennent `pub(crate)` : à la racine de la crate, ils l'étaient déjà de fait.
*Écarté* : tout ouvrir en `pub(crate)`, qui ferait perdre l'encapsulation.

### Imports explicites
Chaque module importe ce qu'il utilise, sans `use super::*` hors des tests : on voit d'où vient un nom.

### Découpage

| Fichier | Devient | Crate |
|---|---|---|
| `metamodel/compile.rs` | `compile.rs`, `compile/{names,layout,constraints}.rs`, `compile/tests/` | `ortelia-model` |
| `document/tests.rs` | `document/tests/` | `ortelia-model` |
| `app.rs` | `app.rs`, `app/{choosers,actions,presentations,window}.rs`, `error.rs`, `error/display.rs` | `ortelia-config` |
| `check.rs` | `check.rs`, `check/{checked,paths,sources,window,presentations,actions}.rs` | `ortelia-config` |
| `tests/app.rs` | `tests/app/` : un seul exécutable de test, comme avant | `ortelia-config` |
| `form.rs` | `form.rs`, `form/{cells,choosing,problems,editing,refresh,calendar,view,links}.rs` | `ortelia-presentation` |
| `lib.rs` | `lib.rs` (modules et réexports), `ui_texts.rs`, `intent.rs`, `state.rs`, `state/{opening,dialogs,dispatch,choosing,refresh}.rs` | `ortelia-presentation` |
| `model_editor_tests.rs`, `content_tests.rs` | `tests/model_editor/`, `tests/content/` | `ortelia-presentation` |

### Place des tests
Un test qui ne concerne qu'un module est à côté de lui (`<module>/tests.rs`). Un test qui passe par toute l'application est dans `src/tests/`, un fichier par sujet. Le suffixe `_tests` disparaît.
*Écarté* : le dossier `tests/` de la crate, où un test ne verrait plus que l'API publique et où chaque fichier serait un exécutable à lier.

### Retrait de `ortelia-expr`
La crate est vide. Le test de la règle « même niveau » utilise deux crates `ortelia-ui-*`, le seul niveau qui puisse en compter plusieurs.

## Risks / Trade-offs

- **Un déplacement change un comportement sans le dire** (ordre des modules, macros, nom de test) → comparaison des lignes de code avant et après, mêmes tests en même nombre, schémas et captures inchangés.
- **`git blame` coupé** → `git log --follow` et `git blame -C` suivent les lignes déplacées.
- **Conflits avec un travail en cours** → aucune autre branche n'est ouverte.
