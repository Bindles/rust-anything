<!-- i18n: source=611137c1 status=draft -->

# Modules, crates et tests

<div class="lede">

Un programme d’un seul fichier avec cinquante fonctions est difficile à lire. Ce chapitre montre
comment découper le code en modules et en fichiers, comment utiliser les bibliothèques d’autres
personnes, et comment écrire des tests pour pouvoir modifier le code sans crainte.

</div>

> **Ce que vous allez apprendre.**
>
> - Comment `mod`, `pub` et `use` organisent le code.
> - Comment découper un programme en plusieurs fichiers.
> - Comment ajouter une bibliothèque (une *crate*) avec `cargo add`.
> - Comment écrire et lancer des tests avec `cargo test`.

## Les mots que vous allez entendre

- Un **paquet** (*package*) est ce que crée `cargo new` : un dossier contenant un fichier
  `Cargo.toml`.
- Une **crate** est une unité de compilation : soit un programme (une *crate binaire*, qui commence
  à `src/main.rs`), soit une bibliothèque (une *crate de bibliothèque*, qui commence à
  `src/lib.rs`). Un paquet contient une ou plusieurs crates.
- Un **module** est un groupe de code portant un nom, à l’intérieur d’une crate.

## Les modules

Un module regroupe des éléments liés et décide lesquels sont visibles de l’extérieur. Vous en
écrivez un avec `mod` :

**src/main.rs**

``` rust
mod garden {
    pub fn plant(seed: &str) -> String {
        format!("planted {seed}")
    }

    pub mod vegetables {
        pub fn best() -> &'static str {
            "carrot"
        }
    }
}

fn main() {
    println!("{}", garden::plant("beans"));
    println!("{}", garden::vegetables::best());
}
```

**Sortie**

``` text
planted beans
carrot
```

Les modules forment un arbre (Figure 16). Vous le parcourez avec `::`, comme les dossiers d’un
chemin.

<figure>
<img src="figures/module-tree.svg"
alt="Figure 16. Une crate est un arbre de modules. La crate elle-même est la racine. Un chemin comme crate::kitchen::cook désigne une fonction en descendant dans l’arbre." />
<figcaption aria-hidden="true"><strong>Figure 16.</strong> Une crate est un arbre de modules. La
crate elle-même est la racine. Un chemin comme crate::kitchen::cook désigne une fonction en
descendant dans l’arbre.</figcaption>
</figure>

### Les éléments sont privés par défaut

> **Prédisez d'abord.**
>
> `plant` est écrite sans `pub`. `main` se trouve en dehors du module `garden` et l’appelle. Est-ce
> que cela compile ?

**src/main.rs**

``` rust
mod garden {
    fn plant() {
        println!("planting");
    }
}

fn main() {
    garden::plant();
}
```

**Ce que dit le compilateur**

``` text
error[E0603]: function `plant` is private
 --> src/main.rs:8:13
  |
8 |     garden::plant();
  |             ^^^^^ private function
  |
note: the function `plant` is defined here
 --> src/main.rs:2:5
  |
2 |     fn plant() {
  |     ^^^^^^^^^^
```

Les éléments d’un module sont privés : le code extérieur ne peut pas y accéder. Ajoutez `pub` pour
en partager un. C’est un bon choix par défaut. Un module peut garder ses fonctions d’aide cachées et
ne montrer au reste du programme qu’un petit ensemble de fonctions bien rangées.

### Des noms plus courts avec use

Écrire de longs chemins devient pénible. `use` fait entrer un nom dans la portée (scope) :

**src/main.rs**

``` rust
mod shapes {
    pub fn square(n: u32) -> u32 {
        n * n
    }

    pub fn cube(n: u32) -> u32 {
        n * square(n)
    }
}

use shapes::cube;

fn main() {
    println!("{}", cube(3));
    println!("{}", shapes::square(4));
}
```

**Sortie**

``` text
27
16
```

Vous avez déjà utilisé `use` pour `std::collections::HashMap`. À l’intérieur d’un module, `super::`
signifie « le module au-dessus de moi », et `crate::` signifie « la racine de cette crate ».

## Découper en fichiers

Quand un module grossit, donnez-lui son propre fichier. Placez le code dans `src/garden.rs`, et dans
`src/main.rs` écrivez `mod garden;` avec un point-virgule à la place des accolades. Rust charge le
fichier pour vous.

``` text
my_project/
├── Cargo.toml
└── src/
    ├── main.rs      contient la ligne  mod garden;
    └── garden.rs    contient le code du module garden
```

**src/garden.rs**

``` rust
pub fn plant(seed: &str) -> String {
    format!("planted {seed}")
}
```

**src/main.rs**

``` rust
mod garden;

fn main() {
    println!("{}", garden::plant("beans"));
}
```

Le code est exactement ce qu’il était dans `mod garden { ... }`, simplement déplacé. Les accolades
deviennent le fichier, et `garden::plant` fonctionne toujours.

## Utiliser une bibliothèque

Les bibliothèques Rust s’appellent des crates, et elles sont partagées sur
[crates.io](https://crates.io). Vous en ajoutez une avec `cargo add`. Prenons un exemple,
`itertools`, une bibliothèque de méthodes d’itérateur supplémentaires.

**Terminal**

``` bash
cargo new greeter
cd greeter
cargo add itertools
```

Cargo modifie `Cargo.toml` à votre place :

**Cargo.toml**

``` toml
[dependencies]
itertools = "0.15.0"
```

Le numéro de version sera peut-être plus récent quand vous lirez ces lignes, et ce n’est pas un
problème. Utilisez maintenant la crate dans `src/main.rs` :

**src/main.rs**

``` rust
use itertools::Itertools;

fn main() {
    let numbers = [1, 2, 3];
    println!("{}", numbers.iter().join(", "));
}
```

**Terminal**

``` bash
cargo run
```

**Sortie**

``` text
   Compiling either v1.19.0
   Compiling itertools v0.15.0
   Compiling greeter v0.1.0 (/home/you/greeter)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.76s
     Running `target/debug/greeter`
1, 2, 3
```

Cargo a téléchargé la crate et celle dont elle dépend, les a compilées, puis a lancé votre
programme. La première compilation est plus longue, et les suivantes réutilisent le travail déjà
fait. Cargo a aussi écrit un fichier appelé `Cargo.lock`, qui garde les versions exactes utilisées,
pour que votre compilation donne le même résultat demain.

> **Attention.**
>
> Une crate est le code de quelqu’un d’autre, exécuté avec les mêmes droits que le vôtre. Préférez
> les crates très utilisées et bien maintenues, lisez leur documentation sur
> [docs.rs](https://docs.rs), et gardez votre liste de dépendances courte.

## Les tests

Un test est une fonction qui vérifie que d’autre code fonctionne. Rust intègre les tests, sans
bibliothèque supplémentaire. Vous marquez une fonction avec `#[test]`, et vous utilisez
`assert_eq!(left, right)` pour comparer. Un test réussit s’il se termine, et échoue s’il panique.

Il est d’usage de placer les tests dans un module au bas du même fichier, marqué `#[cfg(test)]` pour
qu’il ne soit compilé que lorsque vous testez :

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -5);
    }
}
```

`use super::*;` fait entrer dans les tests tout ce qui se trouve dans le module au-dessus.
Lancez-les avec :

**Terminal**

``` bash
cargo test
```

**Sortie**

``` text
running 2 tests
test tests::adds_two_numbers ... ok
test tests::adds_negative_numbers ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

(`cargo test` affiche encore quelques lignes sur la compilation et sur l’emplacement des tests.
Voici celles qui comptent.) Cassez maintenant un test volontairement. Changez la valeur attendue du
second test en `-6` :

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -6);
    }
}
```

**Ce que dit le compilateur**

``` text
test tests::adds_negative_numbers ... FAILED
assertion `left == right` failed
left: -5
right: -6
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Un bon message d’échec vous donne le nom du test, la ligne, et les deux valeurs. Remarquez qu’un
test qui échoue n’arrête pas les autres. Corrigez le nombre, relancez, et la ligne redevient verte.

> **Astuce.**
>
> Écrivez un test quand vous trouvez un bogue : écrivez d’abord un test qui échoue à cause du bogue,
> puis corrigez le code jusqu’à ce qu’il réussisse. Le bogue ne pourra plus jamais revenir en
> silence. Plus loin dans ce livre, le plus gros exemple est le
> [chapitre 13](13-project-wordfreq.md), où les tests nous donnent la confiance nécessaire pour
> modifier le code.

Vous pouvez aussi tester qu’une chose tourne mal, avec `#[should_panic]`, et les tests peuvent
renvoyer un `Result`, ce qui permet d’y utiliser `?`. Pour l’instant, `assert_eq!` et `assert!`
couvrent la plupart des besoins.

> **Vous venez d'un autre langage ?.**
>
> - **JavaScript :** `cargo test` ressemble à Jest ou à Vitest, mais il est intégré. **Python :**
>   comme `pytest`, avec le test à côté du code.
> - **Java :** `mod tests` ressemble à une classe JUnit dans le même fichier. **Go :** la même idée
>   que `go test`.
> - **npm, pip, Maven :** `Cargo.toml` correspond à `package.json`, et `Cargo.lock` à
>   `package-lock.json`.

## Remettez les lignes dans l’ordre

> **Remettez les lignes dans l'ordre.**
>
> Ce programme contient un module avec une fonction publique, que `main` appelle grâce à un `use`.
> Remettez les lignes dans l’ordre.
>
> ``` text
>     pub fn hello() -> &'static str {
> mod greet {
> use greet::hello;
> }
>     }
> fn main() {
>         "hello"
> }
>     println!("{}", hello());
> ```

## Essayez

> **Essayez.**
>
> 1.  Retirez le `pub` de `garden::vegetables` et lisez l’erreur.
> 2.  Ajoutez un `#[test]` pour `cube` (dans l’exemple du module), et lancez `cargo test`.
> 3.  Lancez `cargo add fastrand` dans un nouveau projet et regardez ce qui a changé dans
>     `Cargo.toml`.
> 4.  Écrivez un test dont vous attendez qu’il échoue, et lisez le message d’échec en entier.

## Créez-le

> **Créez-le.**
>
> Créez un projet avec un module `temperature` qui contient deux fonctions publiques, `c_to_f` et
> `f_to_c`, du [chapitre 2](02-values-and-variables.md). Déplacez le module dans son propre fichier.
> Ajoutez un module de tests qui vérifie que `c_to_f(100.0) == 212.0` et que la conversion dans un
> sens puis dans l’autre redonne la même valeur (pour une valeur exacte en virgule flottante, comme
> `0.0`).

## Testez-vous

> **Testez-vous.**
>
> 1.  Quelle est la différence entre un paquet, une crate et un module ?
> 2.  Les éléments d’un module sont-ils publics ou privés par défaut ? Comment le changer ?
> 3.  Que fait `use` ?
> 4.  Quelle commande ajoute une bibliothèque à votre projet ?
> 5.  Que fait `#[cfg(test)]` ?
> 6.  *[Chapitre 10](10-traits-and-generics.md) :* Qu’est-ce qu’une contrainte de trait ?
> 7.  *[Chapitre 11](11-closures-and-iterators.md) :* Que fait `.collect()` ?
>
> [Les réponses se trouvent à la fin du livre.](answers.md#answers-12-modules-crates-tests)

> **En résumé.**
>
> - Un paquet contient des crates. Une crate est un arbre de modules. Les chemins utilisent `::`.
> - Les éléments sont privés tant que vous n’écrivez pas `pub`. `use` raccourcit les chemins.
> - `mod name;` charge un module depuis `name.rs`.
> - `cargo add` ajoute une bibliothèque. `Cargo.lock` fixe les versions exactes.
> - `#[test]` et `assert_eq!` écrivent un test. `cargo test` les lance tous.
