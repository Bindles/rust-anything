<!-- i18n: source=b9eac050 status=draft -->

# Petit guide des erreurs du compilateur

<div class="lede">

Vous verrez des erreurs du compilateur tous les jours, et ce sont les professeurs les plus rapides
de Rust. Cette page montre comment en lire une, puis liste les erreurs que les débutants rencontrent
le plus souvent, en langage simple, avec la correction habituelle.

</div>

## Cinq étapes pour n’importe quelle erreur

1.  **Lisez le titre.** C’est la première ligne, qui commence par `error[E....]`. Le code entre
    crochets, comme `E0382`, est le nom de l’erreur. Vous pouvez le chercher sur le web, ou lancer
    `rustc --explain E0382` pour obtenir une longue explication avec des exemples.
2.  **Trouvez l’endroit.** La ligne qui commence par `-->` donne le fichier, la ligne et la colonne.
3.  **Lisez les étiquettes sous le code.** Rust dessine des marques (`^^^` et `---`) accompagnées de
    courtes notes. Ensemble, elles racontent une histoire : où quelque chose a commencé, où il a
    changé, où il a été utilisé.
4.  **Cherchez `help:` et `note:`.** Souvent, la correction est déjà écrite pour vous. Lisez-la
    avant de la recopier. C’est une suggestion, et ce n’est pas toujours la bonne conception.
5.  **Corrigez la première erreur, puis relancez.** Les erreurs suivantes sont souvent causées par
    la première. La corriger en fait parfois disparaître cinq autres.

Lancez `cargo check` après chaque petite modification. C’est le moyen le plus rapide de demander au
compilateur ce qu’il en pense.

## Les erreurs que vous rencontrerez le plus

| Code    | Le titre, en langage simple                                                                                            | La correction habituelle                                                                                                         | Chap.                                                                  |
|---------|------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------|
| `E0382` | Vous avez utilisé une valeur après l’avoir déplacée.                                                                   | Empruntez-la (`&x`) au lieu de la déplacer, ou appelez `.clone()` si vous avez vraiment besoin d’une seconde copie.              | [4](04-ownership.md)                                                   |
| `E0502` | Vous avez essayé de modifier quelque chose pendant qu’il est lu.                                                       | Terminez d’abord avec le lecteur, ou changez l’ordre des lignes.                                                                 | [5](05-borrowing.md)                                                   |
| `E0499` | Deux `&mut` vers la même chose en même temps.                                                                          | N’en utilisez qu’une à la fois. Terminez la première avant de commencer la seconde.                                              | [5](05-borrowing.md)                                                   |
| `E0596` | Vous avez essayé de modifier quelque chose à travers une référence `&`, ou à travers une variable qui n’est pas `mut`. | Écrivez `let mut x`, ou prenez `&mut` dans la signature et passez `&mut x`.                                                      | [2](02-values-and-variables.md), [5](05-borrowing.md)                  |
| `E0384` | Vous avez assigné une valeur à une variable qui n’est pas `mut`.                                                       | Écrivez `let mut x`.                                                                                                             | [2](02-values-and-variables.md)                                        |
| `E0308` | Types incompatibles : le compilateur attendait un type et en a trouvé un autre.                                        | Convertissez (`as`, `.to_string()`, `.parse()`), ou corrigez le type. Cherchez un point-virgule en trop à la fin d’une fonction. | [2](02-values-and-variables.md), [3](03-functions-and-control-flow.md) |
| `E0597` | Une référence survit à ce qu’elle désigne.                                                                             | Gardez le propriétaire en vie plus longtemps, ou renvoyez une valeur que l’appelant possède.                                     | [5](05-borrowing.md)                                                   |
| `E0004` | Un `match` ne couvre pas tous les cas.                                                                                 | Ajoutez la branche manquante, ou `_ =>`.                                                                                         | [7](07-enums-and-match.md)                                             |
| `E0277` | Un type n’a pas la capacité dont le code a besoin (un trait manque).                                                   | Ajoutez la contrainte, dérivez le trait avec `derive`, ou utilisez un autre type. Pour `?` : renvoyez un `Result`.               | [9](09-errors.md), [10](10-traits-and-generics.md)                     |
| `E0106` | Il manque une durée de vie (lifetime).                                                                                 | Ajoutez le `'a` que suggère le compilateur.                                                                                      | [10](10-traits-and-generics.md)                                        |
| `E0603` | Vous avez utilisé quelque chose de privé.                                                                              | Ajoutez-lui `pub`.                                                                                                               | [12](12-modules-crates-tests.md)                                       |

Quatre autres reviennent souvent, et leurs causes sont simples. Les voici, chacune avec le code qui
la provoque.

### E0425 : valeur introuvable (`cannot find value`)

Un nom mal orthographié. Le compilateur devine même ce que vous vouliez écrire.

**src/main.rs**

``` rust
fn main() {
    let total = 5;
    println!("{}", totl);
}
```

**Ce que dit le compilateur**

``` text
error[E0425]: cannot find value `totl` in this scope
 --> src/main.rs:3:20
  |
3 |     println!("{}", totl);
  |                    ^^^^
  |
help: a local variable with a similar name exists
  |
3 |     println!("{}", total);
```

### E0599 : aucune méthode de ce nom (`no method named ...`)

Vous avez appelé une méthode que le type n’a pas. Vérifiez l’orthographe, et cherchez dans la
documentation ce que le type propose. Les entiers ont `abs` et `pow`, par exemple, mais pas
`length`.

**src/main.rs**

``` rust
fn main() {
    let n = 5;
    println!("{}", n.length());
}
```

**Ce que dit le compilateur**

``` text
error[E0599]: no method named `length` found for type `{integer}` in the current scope
 --> src/main.rs:3:22
  |
3 |     println!("{}", n.length());
  |                      ^^^^^^ method not found in `{integer}`
```

### E0433 : type non déclaré (`use of undeclared type`)

Vous avez employé un nom qui n’a pas été importé. Ajoutez la ligne `use` que le compilateur suggère.

**src/main.rs**

``` rust
fn main() {
    let mut m = HashMap::new();
    m.insert(1, 2);
}
```

**Ce que dit le compilateur**

``` text
error[E0433]: cannot find type `HashMap` in this scope
 --> src/main.rs:2:17
  |
2 |     let mut m = HashMap::new();
  |                 ^^^^^^^ use of undeclared type `HashMap`
  |
help: consider importing this struct
  |
1 + use std::collections::HashMap;
```

### E0282 : annotations de type nécessaires (`type annotations needed`)

Rust n’a pas pu déduire un type à partir du code. Dites-le-lui, avec une annotation de type ou avec
le turbofish (le « poisson turbo » `::<T>`).

**src/main.rs**

``` rust
fn main() {
    let items = Vec::new();
    println!("{}", items.len());
}
```

**Ce que dit le compilateur**

``` text
error[E0282]: type annotations needed for `Vec<_>`
 --> src/main.rs:2:9
  |
2 |     let items = Vec::new();
  |         ^^^^^   ---------- type must be known at this point
```

Dans ce programme, la liste ne reçoit jamais d’élément, donc Rust n’a aucun moyen de connaître son
type. Écrivez `let items: Vec<i32> = Vec::new();`, ou ajoutez un élément.

## Quelques habitudes qui font gagner du temps

- **Ne vous battez pas contre le compilateur en devinant.** Demandez-vous de quelle idée parle
  l’erreur. Presque toutes sont l’une de celles-ci : *utilisé après un déplacement*
  ([chapitre 4](04-ownership.md)), *emprunté deux fois* ou *emprunté pendant une modification*
  ([chapitre 5](05-borrowing.md)).
- **Dessinez.** Écrivez les variables sous forme de boîtes et tracez une flèche pour chaque
  référence. L’image du [chapitre 4](04-ownership.md) explique la plupart des erreurs.
- **Réduisez l’exemple.** Supprimez du code jusqu’à ce que l’erreur soit la seule chose qui reste.
  La forme du problème devient claire, et c’est la meilleure façon de demander de l’aide.
- **Faites confiance à la ligne `help:`, mais vérifiez-la.** Ajouter `.clone()` ou `mut` là où le
  compilateur le dit est souvent juste, et cache parfois un problème de conception.
- **Relisez l’erreur demain.** Une erreur qui n’avait aucun sens le lundi se lit souvent comme du
  français courant le vendredi.
