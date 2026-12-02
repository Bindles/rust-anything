<!-- i18n: source=768e7a61 status=draft -->

# Aide-mémoire

<div class="lede">

Tout le livre, en quelques pages. Servez-vous-en pour retrouver un détail. Il ne remplace pas les
chapitres.

</div>

## Variables et types

| Vous voulez                                 | Vous écrivez                                             |
|---------------------------------------------|----------------------------------------------------------|
| Une variable fixe                           | `let x = 5;`                                             |
| Une variable modifiable                     | `let mut x = 5;`                                         |
| Une constante                               | `const MAX: u32 = 100;`                                  |
| Une nouvelle variable, même nom (masquage)  | `let x = x + 1;`                                         |
| Un type explicite                           | `let x: i64 = 5;`                                        |
| Convertir entre des nombres                 | `x as f64`                                               |
| Entiers                                     | `i8 i16 i32 i64 i128 isize`, `u8 u16 u32 u64 u128 usize` |
| Flottants                                   | `f32 f64`                                                |
| Autres                                      | `bool`, `char` (`'a'`), `&str` (`"text"`), `String`      |
| Un tuple, et ses éléments                   | `let t = (1, "a");` `t.0` `t.1`                          |
| Un tableau de trois éléments, de cinq zéros | `[1, 2, 3]`, `[0; 5]`                                    |

## Fonctions et flux de contrôle

| Vous voulez                       | Vous écrivez                                           |
|-----------------------------------|--------------------------------------------------------|
| Une fonction                      | `fn add(a: i32, b: i32) -> i32 { a + b }`              |
| Sortir plus tôt                   | `return x;`                                            |
| Si / sinon                        | `if a > b { ... } else if a == b { ... } else { ... }` |
| Un `if` comme valeur              | `let v = if ok { 1 } else { 2 };`                      |
| Boucler sans fin, avec une valeur | `let r = loop { break 5; };`                           |
| Tant que                          | `while n > 0 { n -= 1; }`                              |
| Parcourir un intervalle           | `for i in 0..5 { }`, `for i in 0..=5 { }`              |
| Parcourir une liste               | `for x in &list { }`, `for x in &mut list { }`         |
| À l’envers                        | `for i in (0..5).rev() { }`                            |
| Un commentaire                    | `// text`                                              |

## Possession et emprunt

| Règle                     | En clair                                                                          |
|---------------------------|-----------------------------------------------------------------------------------|
| Propriétaire              | Chaque valeur a exactement un propriétaire.                                       |
| Déplacement               | Assigner ou passer une valeur possédée la déplace. L’ancien nom est mort.         |
| Destruction               | Quand le propriétaire sort de la portée, la valeur est détruite.                  |
| Copie                     | Les nombres, `bool`, `char` et les tuples de ces types sont copiés, pas déplacés. |
| Clone                     | `x.clone()` fait une vraie copie à la demande.                                    |
| Emprunt partagé           | `&x`. Autant que vous voulez. Lecture seule.                                      |
| Emprunt mutable           | `&mut x`. Un seul, et aucun `&` à côté.                                           |
| Un emprunt dure           | De l’endroit où il est créé jusqu’à sa dernière utilisation.                      |
| Pas de référence pendante | Une référence ne peut pas survivre à la valeur qu’elle désigne.                   |

| Paramètre        | Sens                                                                     |
|------------------|--------------------------------------------------------------------------|
| `s: String`      | Prendre la possession.                                                   |
| `s: &str`        | Regarder le texte. À préférer pour un texte que vous ne faites que lire. |
| `s: &mut String` | Emprunter pour modifier.                                                 |
| `xs: &[i32]`     | Regarder une liste ou un tableau.                                        |

## Structures, énumérations et match

| Vous voulez            | Vous écrivez                                                        |
|------------------------|---------------------------------------------------------------------|
| Une structure          | `struct P { x: i32, y: i32 }`                                       |
| En créer une           | `let p = P { x: 1, y: 2 };`                                         |
| Une méthode            | `impl P { fn len(&self) -> i32 { self.x } }`                        |
| Une fonction associée  | `impl P { fn new() -> P { P { x: 0, y: 0 } } }`, appelée `P::new()` |
| Afficher pour déboguer | `#[derive(Debug)]`, puis `{:?}` ou `{:#?}`                          |
| Une énumération        | `enum Shape { Circle(f64), Rect { w: f64, h: f64 }, Empty }`        |
| Match                  | `match v { Shape::Empty => 0.0, Shape::Circle(r) => r, _ => 1.0 }`  |
| Motifs de `match`      | `1 \| 2`, `3..=9`, `x if x > 5`, `_`                                 |
| Un seul cas            | `if let Some(x) = opt { }`                                          |

## Option et Result

| Vous avez                                    | Vous écrivez                                                |
|----------------------------------------------|-------------------------------------------------------------|
| Une valeur qui peut manquer                  | `Option<T>` : `Some(x)` ou `None`                           |
| Une valeur par défaut si elle manque         | `opt.unwrap_or(0)`                                          |
| Un résultat qui peut échouer                 | `Result<T, E>` : `Ok(x)` ou `Err(e)`                        |
| Remonter l’erreur                            | `let x = thing()?;` (la fonction doit renvoyer un `Result`) |
| Analyser un texte                            | `"42".parse::<i32>()`                                       |
| De `Option` à `Result`                       | `opt.ok_or("missing")`                                      |
| Un plantage (tests et expériences seulement) | `.unwrap()`, `.expect("why")`                               |
| Un `main` qui peut échouer                   | `fn main() -> Result<(), Box<dyn std::error::Error>>`       |

## Collections

| Vous voulez                      | Vous écrivez                                                                 |
|----------------------------------|------------------------------------------------------------------------------|
| Une liste                        | `let mut v = vec![1, 2, 3]; v.push(4);`                                      |
| Accéder à un élément sans risque | `v.get(i)` renvoie `Option<&T>`                                              |
| Longueur, dernier élément        | `v.len()`, `v.pop()`                                                         |
| Du texte                         | `let mut s = String::from("hi"); s.push_str("!");`                           |
| Construire du texte              | `format!("{a}-{b}")`                                                         |
| Les caractères d’un texte        | `s.chars()` (jamais `s[0]`)                                                  |
| Une table                        | `use std::collections::HashMap; let mut m = HashMap::new(); m.insert(k, v);` |
| Chercher                         | `m.get(&k)` renvoie `Option<&V>`                                             |
| Compter avec une table           | `*m.entry(k).or_insert(0) += 1;`                                             |
| Trier                            | `v.sort()`, `v.sort_by_key(\|x\| x.len())`                                     |

## Itérateurs et fermetures

| Vous voulez                                              | Vous écrivez                                                          |
|----------------------------------------------------------|-----------------------------------------------------------------------|
| Une fermeture                                            | `\|x\| x * 2`                                                           |
| Parcourir par emprunt / par emprunt mutable / par valeur | `.iter()` / `.iter_mut()` / `.into_iter()`                            |
| Transformer                                              | `.map(\|x\| x * 2)`                                                     |
| En garder une partie                                     | `.filter(\|x\| **x > 3)` (sur `.iter()`, une référence à une référence) |
| Rassembler                                               | `.collect::<Vec<_>>()`                                                |
| Additionner, compter                                     | `.sum::<i32>()`, `.count()`                                           |
| Le premier qui correspond                                | `.find(\|x\| ...)` renvoie `Option`                                     |
| N’importe lequel / tous                                  | `.any(\|x\| ...)`, `.all(\|x\| ...)`                                      |
| Position et élément                                      | `.enumerate()`                                                        |
| Deux listes ensemble                                     | `a.iter().zip(b.iter())`                                              |

## Traits et génériques

| Vous voulez                          | Vous écrivez                                               |
|--------------------------------------|------------------------------------------------------------|
| Une fonction générique               | `fn largest<T: PartialOrd>(xs: &[T]) -> &T`                |
| Un trait                             | `trait Speak { fn speak(&self) -> String; }`               |
| L’implémenter                        | `impl Speak for Dog { fn speak(&self) -> String { ... } }` |
| Accepter n’importe quel type qui l’a | `fn f(x: &impl Speak)` ou `fn f<T: Speak>(x: &T)`          |
| Des traits courants par `derive`     | `#[derive(Debug, Clone, Copy, PartialEq)]`                 |
| Un affichage pour l’utilisateur      | `impl std::fmt::Display for T { ... }`                     |
| Une étiquette de durée de vie        | `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`        |

## Affichage

| Format                              | Affiche                                              |
|-------------------------------------|------------------------------------------------------|
| `{}`                                | Du texte simple (demande `Display`)                  |
| `{:?}` / `{:#?}`                    | La forme de débogage / répartie sur plusieurs lignes |
| `{x}`                               | La variable `x`, écrite directement dans le texte    |
| `{:.2}`                             | Deux décimales                                       |
| `{:>6}` `{:<6}` `{:^6}`             | À droite, à gauche, centré sur six colonnes          |
| `{:04}`                             | Complété par des zéros jusqu’à quatre chiffres       |
| `println!` / `print!` / `eprintln!` | Avec saut de ligne / sans / vers l’erreur standard   |

## Modules et Cargo

| Vous voulez                            | Vous écrivez ou lancez                         |
|----------------------------------------|------------------------------------------------|
| Un module                              | `mod garden { pub fn plant() {} }`             |
| Un module dans un fichier              | `mod garden;` et le code dans `src/garden.rs`  |
| Des noms plus courts                   | `use garden::plant;`                           |
| Un nouveau projet                      | `cargo new name`                               |
| Vérifier vite / exécuter / tester      | `cargo check` / `cargo run` / `cargo test`     |
| Passer des arguments à votre programme | `cargo run -- arg1 arg2`                       |
| Compilation en mode release            | `cargo build --release`                        |
| Ajouter une bibliothèque               | `cargo add name`                               |
| Formater / analyser                    | `cargo fmt` / `cargo clippy`                   |
| Expliquer une erreur                   | `rustc --explain E0382`                        |
| Un test                                | `#[test] fn works() { assert_eq!(1 + 1, 2); }` |
