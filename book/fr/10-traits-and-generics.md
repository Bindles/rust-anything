<!-- i18n: source=35654892 status=draft -->

# Traits et génériques, en douceur

<div class="lede">

Jusqu’ici, chaque fonction travaillait avec un type précis. Souvent, vous voulez que le même code
fonctionne pour de nombreux types : trouver le plus grand élément de n’importe quelle liste de
choses comparables, ou afficher tout ce qui sait dire son nom. Les génériques et les traits sont la
manière dont Rust y parvient. Nous ne faisons ici que le premier pas, tout en douceur.

</div>

> **Ce que vous allez apprendre.**
>
> - Ce qu’est une fonction générique, et ce que signifie `T`.
> - Ce qu’est un trait, et comment en implémenter un pour vos propres types.
> - Comment dire « tout type qui sait faire ceci » avec une contrainte de trait.
> - Les traits que vous utiliserez en permanence : `Debug`, `Display`, `Clone`, `PartialEq`.
> - Ce que le compilateur veut dire quand il parle de *durée de vie*, et quoi faire pour l’instant.

## Vous avez déjà utilisé des génériques

Regardez en arrière : `Vec<i32>`, `Option<String>`, `HashMap<&str, u32>`. La partie entre chevrons
est un *paramètre de type*. `Vec<T>` est une seule définition qui fonctionne pour n’importe quel
`T`. C’est un type **générique** (generic).

Vous pouvez aussi écrire des fonctions génériques. Commencez par une fonction qui trouve le plus
grand nombre d’une liste, pour `i32` seulement :

**src/main.rs**

``` rust
fn largest_i32(list: &[i32]) -> &i32 {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest_i32(&[3, 9, 4]));
}
```

**Sortie**

``` text
9
```

Pour qu’elle fonctionne avec tous les types, remplacez `i32` par un paramètre de type `T` :

> **Prédisez d'abord.**
>
> Nous avons remplacé `i32` par `T`, et rien d’autre. Est-ce que cela compile ? Qu’est-ce qui peut
> poser problème quand vous comparez deux valeurs d’un type inconnu ?

**src/main.rs**

``` rust
fn largest<T>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
}
```

**Ce que dit le compilateur**

``` text
error[E0369]: binary operation `>` cannot be applied to type `&T`
 --> src/main.rs:4:17
  |
4 |         if item > best {
  |            ---- ^ ---- &T
  |            |
  |            &T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
1 | fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
  |             ++++++++++++++++++++++
```

`T` peut être *n’importe quel* type, et tous les types ne se comparent pas avec `>`. Un type qui
représente « n’importe quoi » ne sait rien faire, tant que vous n’avez pas dit ce qu’il doit savoir
faire. La ligne d’aide du compilateur montre exactement comment : **restreindre `T` avec un trait**.

**src/main.rs**

``` rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
    println!("{}", largest(&[1.5, 0.2]));
    println!("{}", largest(&["pear", "apple", "zebra"]));
}
```

**Sortie**

``` text
9
1.5
zebra
```

Une seule fonction fonctionne maintenant pour les entiers, les flottants et le texte.
`T: PartialOrd` se lit « tout type `T` dont les valeurs peuvent être comparées et ordonnées ». Cette
condition est une **contrainte de trait** (trait bound).

## Les traits : un comportement partagé

Un **trait** est une liste de choses qu’un type sait faire. C’est une promesse : *tout type qui
implémente ce trait possède ces méthodes.* Si vous connaissez les interfaces de Java, de C# ou de
TypeScript, un trait en est très proche.

**src/main.rs**

``` rust
trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Cat {
    name: String,
}

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("Woof!")
    }
}

impl Speak for Cat {
    fn speak(&self) -> String {
        format!("{} says meow", self.name)
    }
}

fn main() {
    let dog = Dog;
    let cat = Cat { name: String::from("Tom") };
    println!("{}", dog.speak());
    println!("{}", cat.speak());
}
```

**Sortie**

``` text
Woof!
Tom says meow
```

`trait Speak { ... }` liste la signature de la méthode. `impl Speak for Dog { ... }` dit « `Dog`
tient cette promesse » et donne le corps. Un type peut implémenter plusieurs traits.

Écrivons maintenant une fonction qui accepte **n’importe quel** type implémentant `Speak` :

**src/main.rs**

``` rust
trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Robot;

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("Woof!")
    }
}

impl Speak for Robot {
    fn speak(&self) -> String {
        String::from("Beep.")
    }
}

fn announce(animal: &impl Speak) {
    println!("Listen: {}", animal.speak());
}

fn announce_twice<T: Speak>(animal: &T) {
    println!("{} {}", animal.speak(), animal.speak());
}

fn main() {
    announce(&Dog);
    announce(&Robot);
    announce_twice(&Robot);
}
```

**Sortie**

``` text
Listen: Woof!
Listen: Beep.
Beep. Beep.
```

`&impl Speak` et `<T: Speak>` veulent dire la même chose. La première forme est plus courte, la
seconde est plus souple. Rust transforme chacune en code machine spécialisé pour chaque type que
vous utilisez réellement. Il n’y a donc aucune recherche à l’exécution, et la vitesse égale celle
d’une fonction que vous auriez écrite à la main pour chaque type. Le prix se paie à la compilation :
plus de code à compiler, et un programme plus gros. (Rust a aussi un moyen de décider à l’exécution.
Ce sera pour plus tard.)

Un trait peut contenir une méthode *par défaut* (default method), que les types peuvent utiliser
telle quelle ou remplacer :

**src/main.rs**

``` rust
trait Greet {
    fn name(&self) -> String;

    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Person(String);

impl Greet for Person {
    fn name(&self) -> String {
        self.0.clone()
    }
}

fn main() {
    println!("{}", Person(String::from("Ada")).greet());
}
```

**Sortie**

``` text
Hello, Ada!
```

## Les traits que vous utiliserez tous les jours

La bibliothèque standard définit de nombreux traits. Quelques-uns apparaissent dans presque tous les
programmes.

| Trait        | Ce qu’il vous apporte                                             | Comment l’obtenir                  |
|--------------|-------------------------------------------------------------------|------------------------------------|
| `Debug`      | L’affichage avec `{:?}`                                           | `#[derive(Debug)]`                 |
| `Clone`      | `.clone()`                                                        | `#[derive(Clone)]`                 |
| `Copy`       | Copier au lieu de déplacer (petits types, uniquement sur la pile) | `#[derive(Clone, Copy)]`           |
| `PartialEq`  | `==` et `!=`                                                      | `#[derive(PartialEq)]`             |
| `PartialOrd` | `<`, `>`, et ainsi de suite                                       | `#[derive(PartialEq, PartialOrd)]` |
| `Display`    | L’affichage avec `{}`                                             | Vous l’écrivez à la main           |

`derive` demande au compilateur d’écrire l’implémentation à votre place. Voici un type avec
plusieurs traits dérivés :

**src/main.rs**

``` rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a;
    println!("{:?} {:?}", a, b);
    println!("equal? {}", a == b);
    println!("moved? no: Point is Copy, so a is still usable: {}", a.x);
}
```

**Sortie**

``` text
Point { x: 1, y: 2 } Point { x: 1, y: 2 }
equal? true
moved? no: Point is Copy, so a is still usable: 1
```

Comme `Point` est `Copy`, `let b = a;` copie au lieu de déplacer (comparez avec le
[chapitre 4](04-ownership.md)).

`Display` ne peut pas être dérivé, parce que vous seul savez à quoi votre type doit ressembler. Sans
lui, `println!("{}", p)` est une erreur :

**src/main.rs**

``` rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p);
}
```

**Ce que dit le compilateur**

``` text
error[E0277]: `Point` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:20
  |
8 |     println!("{}", p);
  |               --   ^ `Point` cannot be formatted with the default formatter
```

Écrivez-le donc :

**src/main.rs**

``` rust
use std::fmt;

struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p);
    println!("{}", p.to_string());
}
```

**Sortie**

``` text
(1, 2)
(1, 2)
```

La forme de `fmt` est toujours la même : vous écrivez dans `f` avec `write!`. En prime, tout ce qui
implémente `Display` obtient `.to_string()` gratuitement.

> **Vous venez d'un autre langage ?.**
>
> - **Java, C#, TypeScript :** un trait ressemble à une interface. Différences : un type reçoit un
>   trait par un bloc `impl` séparé, et vous pouvez implémenter votre propre trait pour un type de
>   la bibliothèque standard.
> - **Python :** un trait ressemble à un protocole ou à une classe de base abstraite. `Display`
>   correspond à `__str__`, `Debug` à `__repr__`, `PartialEq` à `__eq__`.
> - **C++ :** les génériques ressemblent aux templates, avec une différence : la contrainte de trait
>   est vérifiée quand la fonction est écrite, et non à chaque utilisation, donc les messages
>   d’erreur sont courts. (Les concepts de C++20 font quelque chose de semblable.)
> - **Go :** comme une interface, mais un type dit explicitement quels traits il implémente.

## Un premier regard sur les durées de vie

Vous allez bientôt rencontrer une erreur à propos des *durées de vie* (lifetimes). Mieux vaut la
voir ici, avec une explication calme, que de la rencontrer plus tard dans la précipitation.

> **Pour plus tard.**
>
> Les durées de vie forment un sujet plus vaste, et ce livre n’a pas besoin d’aller plus loin que
> cette page. Au début, vous les écrirez rarement.

Voici une fonction qui renvoie la plus longue de deux chaînes :

**src/main.rs**

``` rust
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Ce que dit le compilateur**

``` text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:33
  |
1 | fn longest(a: &str, b: &str) -> &str {
  |               ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
1 | fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
  |           ++++     ++          ++          ++
```

La fonction renvoie une référence. Une référence doit pointer vers quelque chose qui vit assez
longtemps ([chapitre 5](05-borrowing.md)). Le compilateur a besoin de savoir : la réponse
emprunte-t-elle à `a`, ou à `b` ? Vous le lui dites avec un **nom de durée de vie**, écrit `'a`. Il
signifie : « le résultat ne vit pas plus longtemps que les entrées dont il provient ».

**src/main.rs**

``` rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Sortie**

``` text
hello
```

Une durée de vie, c’est le temps pendant lequel une référence reste valide, et `'a` n’en est que le
nom. Dans une signature, c’est une étiquette qui relie les références qui entrent à la référence qui
sort. Elle ne change rien à la durée pendant laquelle une valeur vit. Elle dit seulement au
compilateur comment ces références sont liées, afin qu’il puisse vérifier votre code. Quand le
compilateur en demande une, ajoutez l’étiquette qu’il suggère, comme ci-dessus. Si une fonction a
exactement une référence parmi ses entrées (ou si c’est une méthode qui prend `&self`), le
compilateur remplit l’étiquette à votre place. C’est pourquoi `first_word(s: &str) -> &str` du
[chapitre 5](05-borrowing.md) compilait sans elle.

## Remettez les lignes dans l’ordre

> **Remettez les lignes dans l'ordre.**
>
> Ce programme définit un trait `Area`, l’implémente pour `Square` et affiche une aire. Remettez les
> lignes dans l’ordre.
>
> ``` text
>     println!("{}", s.area());
> }
> impl Area for Square {
>     fn area(&self) -> u32;
> struct Square(u32);
> fn main() {
>     }
>         self.0 * self.0
> trait Area {
>     let s = Square(4);
> }
>     fn area(&self) -> u32 {
> }
> ```

## Essayez

> **Essayez.**
>
> 1.  Ajoutez un troisième type qui implémente `Speak` et appelez `announce` dessus.
> 2.  Ajoutez `#[derive(Debug)]` à `Robot` et affichez-le avec `{:?}`.
> 3.  Modifiez `Point` pour que `a == b` soit faux, puis dérivez `PartialOrd` et essayez `a < b`.
> 4.  Dans `longest`, retirez le `<'a>` et relisez l’erreur. Que dit maintenant la ligne `help:` ?

## Créez-le

> **Créez-le.**
>
> Écrivez un trait `Shape` avec une méthode `fn area(&self) -> f64` et une méthode
> `fn name(&self) -> String`. Implémentez-le pour `Circle { radius: f64 }` et
> `Rect { w: f64, h: f64 }`. Écrivez une fonction générique
> `fn describe<T: Shape>(shape: &T) -> String` qui renvoie un texte comme `circle: 78.5`.

## Testez-vous

> **Testez-vous.**
>
> 1.  Que représente le `T` dans `fn largest<T: PartialOrd>` ? Qu’ajoute `: PartialOrd` ?
> 2.  Qu’est-ce qu’un trait, en une phrase ?
> 3.  Quelle est la différence entre `Debug` et `Display` ? Lequel pouvez-vous dériver ?
> 4.  Qu’est-ce que `#[derive(Clone, Copy)]` change pour une structure ?
> 5.  Que dit au compilateur une durée de vie comme `'a` ?
> 6.  *[Chapitre 7](07-enums-and-match.md) :* Qu’est-ce que `Option<T>` ?
> 7.  *[Chapitre 4](04-ownership.md) :* Quelle est la différence entre déplacer et copier ?
>
> [Les réponses se trouvent à la fin du livre.](answers.md#answers-10-traits-and-generics)

> **En résumé.**
>
> - Une fonction ou un type générique utilise un paramètre de type, comme `T`, pour fonctionner avec
>   de nombreux types.
> - Un trait est un ensemble de méthodes qu’un type promet d’avoir. `impl Trait for Type` tient la
>   promesse.
> - Une contrainte de trait (`T: Speak` ou `&impl Speak`) dit ce qu’un type générique doit savoir
>   faire.
> - `derive` écrit à votre place les traits courants. `Display`, vous l’écrivez vous-même.
> - Une étiquette de durée de vie comme `'a` relie les références qui entrent à celle qui sort.
