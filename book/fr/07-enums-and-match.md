<!-- i18n: source=5a18260a status=draft -->

# Énumérations, Option et match

<div class="lede">

Une structure dit « une valeur a *ceci et ceci et ceci* ». Une énumération dit « une valeur est
*ceci ou cela ou autre chose* ». Avec `match`, les énumérations sont la façon dont Rust exprime ce
que d’autres langages confient à `null`, à des drapeaux et à des commentaires.

</div>

> **Ce que vous allez apprendre.**
>
> - Comment définir une énumération, avec ou sans données à l’intérieur.
> - Comment `match` choisit une action, et pourquoi il doit couvrir tous les cas.
> - Ce qu’est `Option`, et comment Rust évite `null`.
> - Comment `if let` traite un seul cas.

## Choisir entre plusieurs sortes

Certaines valeurs existent en quelques sortes bien distinctes. Un feu de circulation est rouge,
orange ou vert. Une pièce est un penny, un nickel, un dime ou un quarter. Une **énumération** (enum,
abréviation de *enumeration*) énumère ces sortes. Chaque sorte s’appelle une **variante**.

**src/main.rs**

``` rust
enum Light {
    Red,
    Yellow,
    Green,
}

fn describe(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        Light::Yellow => "slow down",
        Light::Green => "go",
    }
}

fn main() {
    println!("{}", describe(Light::Red));
    println!("{}", describe(Light::Yellow));
    println!("{}", describe(Light::Green));
}
```

**Sortie**

``` text
stop
slow down
go
```

Vous écrivez une variante avec le nom de l’énumération et `::`, par exemple `Light::Red`. Une valeur
de type `Light` est exactement l’une des trois, jamais deux, et jamais autre chose.

## match

`match` compare une valeur à une liste de **motifs** (patterns), de haut en bas. Le premier motif
qui convient exécute son code (Figure 11). Chaque ligne s’appelle une *branche* (*arm*) : un motif,
`=>` et une expression. Un `match` est aussi une expression, il produit donc une valeur.

<figure>
<img src="figures/match.svg"
alt="Figure 11. Comment match choisit. Il teste la valeur contre chaque motif, de haut en bas, et le premier qui convient l’emporte. S’il manque un cas, le code ne compile pas." />
<figcaption aria-hidden="true"><strong>Figure 11.</strong> Comment match choisit. Il teste la valeur
contre chaque motif, de haut en bas, et le premier qui convient l’emporte. S’il manque un cas, le
code ne compile pas.</figcaption>
</figure>

### match doit couvrir tous les cas

> **Prédisez d'abord.**
>
> Ce `match` n’a pas de branche pour `Dime`. Que fait le compilateur, selon vous ?

**src/main.rs**

``` rust
enum Coin {
    Penny,
    Nickel,
    Dime,
}

fn cents(c: Coin) -> u32 {
    match c {
        Coin::Penny => 1,
        Coin::Nickel => 5,
    }
}

fn main() {
    println!("{}", cents(Coin::Dime));
}
```

**Ce que dit le compilateur**

``` text
error[E0004]: non-exhaustive patterns: `Coin::Dime` not covered
  --> src/main.rs:8:11
   |
 8 |     match c {
   |           ^ pattern `Coin::Dime` not covered
```

Le programme est refusé. Un `match` doit être **exhaustif** (exhaustive) : chaque valeur possible a
besoin d’une branche. C’est un cadeau. Quand vous ajouterez plus tard une variante à une
énumération, le compilateur vous montrera chaque `match` du programme qui a maintenant un trou (sauf
s’il se termine par une branche `_`, qui cache le problème). Vous ne pouvez pas en oublier un.

Pour dire « tout le reste », utilisez le motif `_` :

**src/main.rs**

``` rust
fn main() {
    for n in [0, 1, 7, 15, 42] {
        let kind = match n {
            0 => "zero",
            1 | 2 | 3 => "small",
            4..=10 => "medium",
            x if x % 2 == 0 => "big and even",
            _ => "big and odd",
        };
        println!("{n}: {kind}");
    }
}
```

**Sortie**

``` text
0: zero
1: small
7: medium
15: big and odd
42: big and even
```

Plusieurs nouveaux motifs apparaissent ici : `1 | 2 | 3` signifie « 1 ou 2 ou 3 », `4..=10` est un
intervalle, et `x if x % 2 == 0` lie la valeur à `x` et ajoute une condition (une *garde*, *guard*).
`_` correspond à n’importe quoi.

## Des variantes qui portent des données

Le vrai pouvoir tient à ce qu’une variante peut contenir des valeurs. Chaque variante peut contenir
des choses différentes.

**src/main.rs**

``` rust
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Say(String),
}

fn run(cmd: Command) {
    match cmd {
        Command::Quit => println!("bye"),
        Command::Move { x, y } => println!("moving by {x},{y}"),
        Command::Say(text) => println!("saying: {text}"),
    }
}

fn main() {
    run(Command::Say(String::from("hello")));
    run(Command::Move { x: 3, y: -1 });
    run(Command::Quit);
}
```

**Sortie**

``` text
saying: hello
moving by 3,-1
bye
```

Dans la branche `Command::Say(text)`, le motif *déballe* la donnée et lui donne un nom. Vous ne
pouvez atteindre le texte que lorsque la valeur est réellement un `Say`. Dans beaucoup de langages,
vous utiliseriez une hiérarchie de classes, ou une structure avec un champ « sorte » plus des champs
qui n’ont de sens que pour certaines sortes. Ici, le compilateur garantit que vous ne lisez jamais
le mauvais.

Les énumérations peuvent aussi avoir des méthodes, dans un bloc `impl`, exactement comme les
structures.

## Option : la fin de null

Beaucoup de langages ont une valeur spéciale, `null`, `None` ou `nil`, que n’importe quelle variable
peut contenir en secret. L’utiliser par erreur est une source célèbre de plantages. Rust n’a pas de
`null`. À la place, la bibliothèque standard définit une énumération pour l’idée « il y a peut-être
une valeur, ou peut-être pas » :

``` text
enum Option<T> {
    None,
    Some(T),
}
```

`T` représente n’importe quel type. Une valeur `Option<i32>` est soit `Some(5)`, une boîte qui
contient un nombre, soit `None`, une boîte vide (Figure 12). Vous n’avez pas besoin d’écrire
`Option::` devant : `Some` et `None` sont disponibles partout.

<figure>
<img src="figures/option.svg"
alt="Figure 12. Option est une boîte qui peut être vide. Rust vous oblige à traiter les deux cas avant de regarder à l’intérieur." />
<figcaption aria-hidden="true"><strong>Figure 12.</strong> Option est une boîte qui peut être vide.
Rust vous oblige à traiter les deux cas avant de regarder à l’intérieur.</figcaption>
</figure>

Une fonction qui peut ne pas trouver de réponse renvoie une valeur `Option` :

**src/main.rs**

``` rust
fn first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn main() {
    match first_even(&[1, 3, 4, 6]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
    match first_even(&[1, 3, 5]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
}
```

**Sortie**

``` text
found 4
no even number
```

L’appelant **doit** traiter `None`, car `match` est exhaustif. Et vous ne pouvez pas utiliser une
valeur `Option<i32>` comme si c’était un `i32` :

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: Option<i32> = Some(3);
    let c = a + b;
    println!("{c}");
}
```

**Ce que dit le compilateur**

``` text
error[E0277]: cannot add `Option<i32>` to `i32`
 --> src/main.rs:4:15
  |
4 |     let c = a + b;
  |               ^ no implementation for `i32 + Option<i32>`
```

Voilà toute l’astuce. Le cas « peut manquer » fait partie du type : vous devez donc le traiter avant
que la valeur soit utilisable. Une `String` ne peut jamais être nulle en Rust. Si quelque chose peut
être absent, son type dit `Option<String>`, et le compilateur vous y contraint.

> **Vous venez d'un autre langage ?.**
>
> - **JavaScript, Python, Java, C# :** là-bas, n’importe quelle variable d’objet peut valoir `null`
>   ou `None`, et vous le découvrez quand le programme plante. En Rust, seule une valeur `Option`
>   peut être vide, et le compilateur vérifie chaque utilisation.
> - **C et C++ :** pensez à `Option<&T>` comme à un pointeur soit valide, soit nul, avec un
>   compilateur qui vous force à tester le cas nul.

## Des raccourcis pour Option

Écrire un `match` complet pour chaque `Option` devient long. Trois raccourcis couvrent la plupart
des cas.

**`if let`** exécute du code pour un seul motif et ignore le reste :

**src/main.rs**

``` rust
fn main() {
    let maybe_name: Option<&str> = Some("Ada");

    if let Some(name) = maybe_name {
        println!("hello, {name}");
    }
}
```

**Sortie**

``` text
hello, Ada
```

**`unwrap_or`** donne une valeur par défaut si la boîte est vide :

**src/main.rs**

``` rust
fn main() {
    let scores = [90, 85, 77];
    let best = scores.iter().max().unwrap_or(&0);
    println!("best = {best}");

    let nothing: [i32; 0] = [];
    println!("best = {}", nothing.iter().max().unwrap_or(&0));
}
```

**Sortie**

``` text
best = 90
best = 0
```

**`unwrap` et `expect`** sortent la valeur de la boîte, et **font planter le programme** si la boîte
est vide. Ils conviennent pour de petites expériences, ou quand vous êtes certain que la valeur est
là. Ne les utilisez pas pour des valeurs qui viennent du monde extérieur. Le
[chapitre 9](09-errors.md) montre quoi utiliser à la place.

## Remettez les lignes dans l’ordre

> **Remettez les lignes dans l'ordre.**
>
> Ce programme affiche `stop` pour `Red` et `go` pour tout le reste. Remettez les lignes dans
> l’ordre.
>
> ``` text
>     }
>         _ => "go",
>     match light {
>         Light::Red => "stop",
> fn main() {
>     println!("{}", name(Light::Red));
>     println!("{}", name(Light::Green));
> fn name(light: Light) -> &'static str {
> }
> enum Light { Red, Green }
> }
> ```

## Essayez

> **Essayez.**
>
> 1.  Ajoutez la variante `Light::Flashing` au premier exemple, et lisez l’erreur. Sur quelle ligne
>     pointe-t-elle ?
> 2.  Dans l’exemple `Command`, ajoutez une variante `Shout(String)` et regardez en combien
>     d’endroits le compilateur vous force à faire une mise à jour.
> 3.  Utilisez `if let Some(n) = first_even(&[2, 4])` pour afficher `n`.
> 4.  Essayez `.unwrap()` sur `first_even(&[1, 3])` et lisez le message de panique.

## Créez-le

> **Créez-le.**
>
> Écrivez une énumération `Shape` avec les variantes `Circle(f64)` (un rayon),
> `Rect { w: f64, h: f64 }` et `Square(f64)`. Ajoutez une méthode `area(&self) -> f64` qui utilise
> `match`. Pour le cercle, utilisez `std::f64::consts::PI * r * r`.
>
> Écrivez ensuite `fn largest_area(shapes: &[Shape]) -> Option<f64>` qui renvoie la plus grande
> aire, ou `None` pour une liste vide.

## Testez-vous

> **Testez-vous.**
>
> 1.  Que signifie le fait que `match` soit *exhaustif* ? En quoi est-ce utile ?
> 2.  Quelle est la différence entre `Some(5)` et `None` ?
> 3.  Pourquoi ne pouvez-vous pas additionner une valeur `Option<i32>` et un `i32` ?
> 4.  Quand choisiriez-vous `if let` plutôt que `match` ?
> 5.  Que signifie `_` dans un motif ?
> 6.  *[Chapitre 6](06-structs-and-methods.md) :* Quelle est la différence entre `&self` et
>     `&mut self` ?
> 7.  *[Chapitre 5](05-borrowing.md) :* Combien de références `&mut` vers une même valeur peuvent
>     exister en même temps ?
>
> [Les réponses se trouvent à la fin du livre.](answers.md#answers-07-enums-and-match)

> **En résumé.**
>
> - Une énumération est une valeur qui est l’une de plusieurs variantes, et une variante peut porter
>   des données.
> - `match` compare une valeur à des motifs, et il doit couvrir tous les cas.
> - `Option<T>` vaut `Some(valeur)` ou `None`. Rust n’a pas de `null`.
> - `if let` traite un cas. `unwrap_or` donne une valeur par défaut. `unwrap` plante sur `None`.
