<!-- i18n: source=c739cd00 status=draft -->

# Structures et méthodes

<div class="lede">

Les nombres et le texte ne suffisent pas à la plupart des programmes. Un compte bancaire a un
titulaire et un solde. Un livre a un titre et un nombre de pages. Une *structure* (*struct*) vous
permet de regrouper des valeurs liées sous un seul nom, et de lui donner un comportement.

</div>

> **Ce que vous allez apprendre.**
>
> - Comment définir une structure et créer des valeurs de ce type.
> - Comment afficher une structure pour déboguer.
> - Comment ajouter des méthodes et des fonctions associées avec `impl`.
> - Comment `&self`, `&mut self` et `self` se rattachent à la possession et à l’emprunt.

## Regrouper des données dans une structure

Une **structure** (struct) est un type que vous concevez vous-même. Vous énumérez ses **champs**,
chacun avec un nom et un type.

**src/main.rs**

``` rust
struct Book {
    title: String,
    pages: u32,
    finished: bool,
}

fn main() {
    let book = Book {
        title: String::from("The Rust Programming Language"),
        pages: 560,
        finished: false,
    };

    println!("{} has {} pages", book.title, book.pages);
    println!("finished? {}", book.finished);
}
```

**Sortie**

``` text
The Rust Programming Language has 560 pages
finished? false
```

Pour créer une valeur, vous écrivez le nom de la structure et vous donnez une valeur à chaque champ,
dans l’ordre que vous voulez. Pour accéder à un champ, vous utilisez un point.

Pour modifier un champ, toute la variable doit être `mut`. Rust ne permet pas de marquer des champs
isolés comme modifiables.

**src/main.rs**

``` rust
struct Book {
    title: String,
    pages: u32,
    finished: bool,
}

fn main() {
    let mut book = Book {
        title: String::from("Dune"),
        pages: 412,
        finished: false,
    };
    book.finished = true;
    println!("{} ({} pages) finished: {}", book.title, book.pages, book.finished);
}
```

**Sortie**

``` text
Dune (412 pages) finished: true
```

Quand une variable porte le même nom qu’un champ, vous pouvez écrire ce nom une seule fois. C’est le
*raccourci d’initialisation de champ* (*field init shorthand*) :

**src/main.rs**

``` rust
struct Point {
    x: i32,
    y: i32,
}

fn make_point(x: i32, y: i32) -> Point {
    Point { x, y }
}

fn main() {
    let p = make_point(3, 4);
    println!("({}, {})", p.x, p.y);
}
```

**Sortie**

``` text
(3, 4)
```

### La structure possède ses champs

Une structure *possède* les valeurs qu’elle contient. Le `Book` ci-dessus possède sa chaîne `title`.
Quand le `Book` est détruit, son `title` est détruit avec lui. Toutes les règles du
[chapitre 4](04-ownership.md) s’appliquent : déplacer une structure déplace tout ce qu’elle
contient, et une structure n’est `Copy` que si vous le demandez et que chacun de ses champs est
`Copy`.

## Afficher une structure

Si vous essayez `println!("{}", book)`, le code ne compile pas, car Rust ne sait pas comment vous
voulez qu’un `Book` s’affiche. Pour déboguer, ajoutez une ligne au-dessus de la structure :
`#[derive(Debug)]`. Elle demande au compilateur d’écrire le code à votre place. Utilisez ensuite
`{:?}`, ou `{:#?}` pour une version répartie sur plusieurs lignes.

**src/main.rs**

``` rust
#[derive(Debug)]
struct Book {
    title: String,
    pages: u32,
}

fn main() {
    let book = Book {
        title: String::from("Dune"),
        pages: 412,
    };
    println!("{:?}", book);
    println!("{:#?}", book);
    println!("{} / {}", book.title, book.pages);
}
```

**Sortie**

``` text
Book { title: "Dune", pages: 412 }
Book {
    title: "Dune",
    pages: 412,
}
Dune / 412
```

## Méthodes

Une **méthode** est une fonction qui appartient à une structure. Vous écrivez les méthodes dans un
bloc `impl` (abréviation de *implementation*, « implémentation »). Le premier paramètre d’une
méthode est toujours `self`, qui représente la valeur sur laquelle la méthode est appelée.

> **Prédisez d'abord.**
>
> Ce code contient une méthode appelée `area`. Avant de le lancer, trouvez ce qu’il affiche.
> Regardez les trois façons d’écrire `self`. Que signifie chacune, selon vous ?

**src/main.rs**

``` rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn grow(&mut self, amount: u32) {
        self.width += amount;
        self.height += amount;
    }
}

fn main() {
    let mut big = Rectangle { width: 30, height: 50 };
    let small = Rectangle { width: 10, height: 40 };

    println!("area = {}", big.area());
    println!("can hold small? {}", big.can_hold(&small));

    big.grow(5);
    println!("after grow: {} x {}", big.width, big.height);
}
```

**Sortie**

``` text
area = 1500
can hold small? true
after grow: 35 x 55
```

Vous appelez une méthode avec un point : `big.area()`. Rust passe `big` comme `self` à votre place.
Les trois formes de `self` sont les règles de la possession sous une autre apparence :

| Écriture    | Signification                              | Chapitre |
|-------------|--------------------------------------------|----------|
| `&self`     | Emprunter la valeur pour la **lire**.      | 5        |
| `&mut self` | Emprunter la valeur pour la **modifier**.  | 5        |
| `self`      | **Prendre** la valeur. L’appelant la perd. | 4        |

La plupart des méthodes utilisent `&self`. Employez `&mut self` quand la méthode modifie la valeur,
et `self` rarement : par exemple quand une méthode transforme une valeur en autre chose.

## Fonctions associées

Une fonction d’un bloc `impl` qui n’a **pas** de `self` est une *fonction associée*. Vous l’appelez
avec `::` et le nom du type. L’exemple habituel est une fonction qui crée une valeur, souvent nommée
`new`. Vous en avez déjà utilisé une : `String::from`.

**src/main.rs**

``` rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }

    fn square(size: u32) -> Rectangle {
        Rectangle::new(size, size)
    }
}

fn main() {
    let r = Rectangle::new(3, 4);
    let s = Rectangle::square(5);
    println!("{:?} {:?}", r, s);
    println!("{} x {}", r.width, s.height);
}
```

**Sortie**

``` text
Rectangle { width: 3, height: 4 } Rectangle { width: 5, height: 5 }
3 x 5
```

Vous pouvez avoir autant de blocs `impl` que vous voulez. Ils servent à regrouper des fonctions
liées entre elles.

> **Vous venez d'un autre langage ?.**
>
> - **Python :** `&self` ressemble à `self`, mais Rust indique si une méthode lit, modifie ou
>   consomme la valeur. Il n’y a pas de `__init__` : une structure se crée avec ses champs, et `new`
>   n’est qu’une convention.
> - **JavaScript et Java :** Rust n’a ni classes ni héritage. Une structure contient des données, et
>   `impl` ajoute des méthodes. Pour partager un comportement entre plusieurs types, vous utiliserez
>   des *traits* au [chapitre 10](10-traits-and-generics.md).
> - **C et C++ :** une structure ressemble à une `struct` du C, et `impl` ressemble aux fonctions
>   membres. Il n’y a pas de pointeur caché : `&self` est explicite.

## Structures-tuples

Une structure peut aussi avoir des champs sans nom (c’est une *structure-tuple*, *tuple struct*).
C’est pratique quand un nom pour l’ensemble est utile, mais que des noms pour les parties ne le sont
pas.

**src/main.rs**

``` rust
struct Meters(f64);
struct Rgb(u8, u8, u8);

fn main() {
    let length = Meters(2.5);
    let orange = Rgb(255, 165, 0);
    println!("{} m", length.0);
    println!("rgb({}, {}, {})", orange.0, orange.1, orange.2);
}
```

**Sortie**

``` text
2.5 m
rgb(255, 165, 0)
```

`Meters` et un simple `f64` sont des types différents : vous ne pouvez donc pas passer un nombre
brut là où l’on attend une distance.

## Remettez les lignes dans l’ordre

> **Remettez les lignes dans l'ordre.**
>
> Ce programme définit un `Counter` avec une méthode `increment`, puis l’utilise. Remettez les
> lignes dans l’ordre.
>
> ``` text
>     c.increment();
>     println!("{}", c.count);
>     }
> struct Counter {
>         self.count += 1;
> }
> impl Counter {
> }
>     fn increment(&mut self) {
>     let mut c = Counter { count: 0 };
> fn main() {
>     count: u32,
> }
> ```

## Essayez

> **Essayez.**
>
> 1.  Ajoutez `#[derive(Debug)]` à `Book` et affichez-le avec `{:#?}`.
> 2.  Ajoutez à `Book` une méthode `fn is_long(&self) -> bool` qui renvoie `true` au-delà de 500
>     pages.
> 3.  Faites prendre `&self` au lieu de `&mut self` à `grow`, et lisez l’erreur.
> 4.  Ajoutez `fn finish(&mut self)` à `Book`, qui met `finished` à `true`.

## Créez-le

> **Créez-le.**
>
> Construisez une structure `BankAccount` avec `owner: String` et `balance: i64`.
>
> - `BankAccount::new(owner: &str) -> BankAccount` démarre à `0`. (Utilisez `owner.to_string()`.)
> - `deposit(&mut self, amount: i64)` ajoute au solde.
> - `withdraw(&mut self, amount: i64) -> bool` retire et renvoie `true` seulement s’il y a assez
>   d’argent. Sinon, elle ne change rien et renvoie `false`.
> - `describe(&self) -> String` renvoie un texte comme `Ada: 80`. (Utilisez
>   `format!("{}: {}", ...)`, qui fonctionne comme `println!` mais renvoie une `String`.)
>
> Créez un compte, faites quelques dépôts et un retrait qui échoue, puis affichez les résultats.

## Testez-vous

> **Testez-vous.**
>
> 1.  Quelle est la différence entre une méthode et une fonction associée ?
> 2.  Quelles sont les trois formes du premier paramètre, et que signifie chacune pour la
>     possession ?
> 3.  Qu’ajoutez-vous au-dessus d’une structure pour que `{:?}` fonctionne ?
> 4.  Pouvez-vous rendre modifiable un seul champ d’une structure ?
> 5.  *[Chapitre 5](05-borrowing.md) :* Pourquoi ne pouvez-vous pas appeler `big.grow(5)` si `big` a
>     été créé avec un simple `let` ?
> 6.  *[Chapitre 4](04-ownership.md) :* Si une fonction prend `book: Book` par valeur, que devient
>     votre variable ?
>
> [Les réponses se trouvent à la fin du livre.](answers.md#answers-06-structs-and-methods)

> **En résumé.**
>
> - Une structure regroupe des champs nommés en un seul type. Elle possède ce qu’elle contient.
> - `#[derive(Debug)]` vous permet de l’afficher avec `{:?}` et `{:#?}`.
> - Les méthodes vivent dans des blocs `impl`. `&self` lit, `&mut self` modifie, `self` consomme.
> - Les fonctions sans `self`, comme `new`, s’appellent avec `::`.
