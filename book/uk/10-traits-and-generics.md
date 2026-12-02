<!-- i18n: source=35654892 status=draft -->

# Трейти й узагальнення: перший м’який крок

<div class="lede">

Досі кожна функція працювала з одним конкретним типом. Часто хочеться, щоб той самий код працював із
багатьма типами: знайти найбільший елемент у будь-якому списку речей, які можна порівнювати, або
надрукувати все, що вміє назвати себе. Узагальнення й трейти — це те, як Rust це робить. Тут ми
робимо лише перший, м’який крок.

</div>

> **Що ви дізнаєтеся.**
>
> - Що таке узагальнена функція і що означає `T`.
> - Що таке трейт (trait) і як реалізувати його для власних типів.
> - Як сказати «будь-який тип, що вміє це» за допомогою обмеження трейтом.
> - Трейти, якими ви користуватиметеся постійно: `Debug`, `Display`, `Clone`, `PartialEq`.
> - Що компілятор має на увазі, коли згадує *час життя* (lifetime), і що з ним робити поки що.

## Ви вже користувалися узагальненнями

Озирніться назад: `Vec<i32>`, `Option<String>`, `HashMap<&str, u32>`. Частина в кутових дужках — це
*параметр типу*. `Vec<T>` — одне визначення, що працює для будь-якого `T`. Такий тип називають
**узагальненим** (generic).

Узагальнені функції можна писати й самому. Почнімо з функції, що знаходить найбільше число в списку,
тільки для `i32`:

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

**Вивід**

``` text
9
```

Щоб вона працювала для будь-якого типу, замініть `i32` на параметр типу `T`:

> **Спершу передбачте.**
>
> Ми замінили `i32` на `T` і більше нічого. Чи скомпілюється це? Що може бути не так із порівнянням
> двох значень невідомого типу?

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

**Що каже компілятор**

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

`T` може бути *будь-яким* типом, а не кожен тип можна порівнювати через `>`. Тип, що означає «що
завгодно», не вміє нічого, доки ви не скажете, що саме він має вміти. Підказка компілятора показує,
як це зробити: **обмежте `T` трейтом**.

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

**Вивід**

``` text
9
1.5
zebra
```

Тепер одна функція працює з цілими числами, дробовими числами й текстом. `T: PartialOrd` читається
як «будь-який тип `T`, значення якого можна порівнювати за порядком». Ця умова — **обмеження
трейтом** (trait bound).

## Трейти: спільна поведінка

**Трейт** (trait) — це перелік того, що тип уміє робити. Це обіцянка: *будь-який тип, що реалізує
цей трейт, має ці методи.* Якщо ви знаєте інтерфейси з Java, C# чи TypeScript, то трейт дуже схожий
на них.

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

**Вивід**

``` text
Woof!
Tom says meow
```

`trait Speak { ... }` перелічує сигнатури методів. `impl Speak for Dog { ... }` каже: «`Dog`
дотримується цієї обіцянки» — і дає тіло методу. Тип може реалізувати багато трейтів.

Тепер напишімо функцію, що приймає **будь-який** тип, який реалізує `Speak`:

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

**Вивід**

``` text
Listen: Woof!
Listen: Beep.
Beep. Beep.
```

`&impl Speak` і `<T: Speak>` означають те саме. Перший запис коротший, а другий гнучкіший. Rust
перетворює кожен із них на спеціалізований машинний код для кожного типу, який ви справді
використовуєте, тож пошуку під час виконання немає, і швидкість така сама, як у функції, яку ви
написали б вручну для кожного типу. Плата стягується під час збірки: більше коду для компіляції і
більша програма. (У Rust є й спосіб вирішувати під час виконання. Про нього пізніше.)

Трейт може містити метод *за замовчуванням*: типи можуть узяти його як є або замінити своїм:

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

**Вивід**

``` text
Hello, Ada!
```

## Трейти, якими ви користуватиметеся щодня

Стандартна бібліотека визначає багато трейтів. Кілька з них трапляються майже в кожній програмі.

| Трейт        | Що він дає                                                         | Як його отримати                   |
|--------------|--------------------------------------------------------------------|------------------------------------|
| `Debug`      | Друк через `{:?}`                                                  | `#[derive(Debug)]`                 |
| `Clone`      | `.clone()`                                                         | `#[derive(Clone)]`                 |
| `Copy`       | Копіювання замість переміщення (малі типи, що живуть лише в стеку) | `#[derive(Clone, Copy)]`           |
| `PartialEq`  | `==` і `!=`                                                        | `#[derive(PartialEq)]`             |
| `PartialOrd` | `<`, `>` тощо                                                      | `#[derive(PartialEq, PartialOrd)]` |
| `Display`    | Друк через `{}`                                                    | Пишете вручну                      |

`derive` просить компілятор написати реалізацію за вас. Ось тип із кількома виведеними трейтами:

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

**Вивід**

``` text
Point { x: 1, y: 2 } Point { x: 1, y: 2 }
equal? true
moved? no: Point is Copy, so a is still usable: 1
```

Оскільки `Point` — це `Copy`, `let b = a;` копіює, а не переміщує (порівняйте з [розділом
4](04-ownership.md)).

`Display` вивести не можна, бо лише ви знаєте, як має виглядати ваш тип. Без нього
`println!("{}", p)` — помилка:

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

**Що каже компілятор**

``` text
error[E0277]: `Point` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:20
  |
8 |     println!("{}", p);
  |               --   ^ `Point` cannot be formatted with the default formatter
```

Тож напишімо його:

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

**Вивід**

``` text
(1, 2)
(1, 2)
```

Форма `fmt` завжди однакова: ви пишете в `f` через `write!`. Як бонус, усе, що реалізує `Display`,
безкоштовно отримує `.to_string()`.

> **Прийшли з іншої мови?.**
>
> - **Java, C#, TypeScript:** трейт схожий на інтерфейс. Відмінності: тип отримує трейт окремим
>   блоком `impl`, і ви можете реалізувати власний трейт для типу зі стандартної бібліотеки.
> - **Python:** трейт схожий на протокол або абстрактний базовий клас. `Display` — це `__str__`,
>   `Debug` — `__repr__`, `PartialEq` — `__eq__`.
> - **C++:** узагальнення схожі на шаблони, з однією відмінністю: обмеження трейтом перевіряється
>   тоді, коли функцію написано, а не за кожного використання, тому повідомлення про помилки
>   короткі. (Концепти (concepts) у C++20 роблять щось подібне.)
> - **Go:** схоже на інтерфейс, але тип прямо вказує, які трейти він реалізує.

## Перший погляд на час життя

Незабаром ви натрапите на помилку про *час життя* (lifetime). Краще побачити її тут, зі спокійним
поясненням, ніж зустріти потім, коли поспішаєте.

> **На потім.**
>
> Час життя — більша тема, і цій книзі потрібно не більше, ніж ця сторінка. Початківцем ви рідко
> писатимете їх самі.

Ось функція, що повертає довший із двох рядків:

**src/main.rs**

``` rust
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Що каже компілятор**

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

Функція повертає посилання. Посилання має вказувати на щось, що живе достатньо довго ([розділ
5](05-borrowing.md)). Компілятору потрібно знати: відповідь позичена з `a` чи з `b`? Ви кажете йому
це за допомогою **імені часу життя**, яке пишеться `'a`. Воно означає: «результат живе не довше за
вхідні дані, з яких він узятий».

**src/main.rs**

``` rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Вивід**

``` text
hello
```

Час життя — це те, скільки посилання лишається дійсним, а `'a` — лише його ім’я. У сигнатурі це
позначка, що зв’язує посилання на вході з посиланням на виході. Вона не змінює того, скільки щось
живе. Вона лише повідомляє компілятору, як вони пов’язані, щоб він міг перевірити ваш код. Коли
компілятор просить таку позначку, додайте ту, яку він пропонує, як вище. Якщо серед вхідних даних
функції рівно одне посилання (або це метод, що приймає `&self`), компілятор підставляє позначку сам.
Саме тому `first_word(s: &str) -> &str` у [розділі 5](05-borrowing.md) скомпілювалася без неї.

## Розставте рядки по порядку

> **Розставте рядки по порядку.**
>
> Ця програма визначає трейт `Area`, реалізує його для `Square` і друкує площу. Розставте рядки по
> порядку.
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

## Спробуйте

> **Спробуйте.**
>
> 1.  Додайте третій тип, що реалізує `Speak`, і викличте для нього `announce`.
> 2.  Додайте `#[derive(Debug)]` до `Robot` і надрукуйте його через `{:?}`.
> 3.  Змініть `Point` так, щоб `a == b` було хибним, потім виведіть `PartialOrd` і спробуйте
>     `a < b`.
> 4.  У `longest` приберіть `<'a>` і знову прочитайте помилку. Що тепер каже `help:`?

## Зробіть самі

> **Зробіть самі.**
>
> Напишіть трейт `Shape` з методом `fn area(&self) -> f64` і методом `fn name(&self) -> String`.
> Реалізуйте його для `Circle { radius: f64 }` і `Rect { w: f64, h: f64 }`. Напишіть узагальнену
> функцію `fn describe<T: Shape>(shape: &T) -> String`, що повертає текст на кшталт `circle: 78.5`.

## Перевірте себе

> **Перевірте себе.**
>
> 1.  Що означає `T` у `fn largest<T: PartialOrd>`? Що додає `: PartialOrd`?
> 2.  Що таке трейт, одним реченням?
> 3.  Чим відрізняються `Debug` і `Display`? Який із них можна вивести через `derive`?
> 4.  Що змінює `#[derive(Clone, Copy)]` для структури?
> 5.  Що повідомляє компілятору час життя на кшталт `'a`?
> 6.  *З [розділу 7](07-enums-and-match.md):* Що таке `Option<T>`?
> 7.  *З [розділу 4](04-ownership.md):* Чим відрізняється переміщення від копіювання?
>
> [Відповіді — в кінці книги.](answers.md#answers-10-traits-and-generics)

> **Підсумок.**
>
> - Узагальнена функція чи тип використовує параметр типу, наприклад `T`, щоб працювати з багатьма
>   типами.
> - Трейт — це набір методів, які тип обіцяє мати. `impl Trait for Type` дотримується обіцянки.
> - Обмеження трейтом (`T: Speak` або `&impl Speak`) каже, що має вміти узагальнений тип.
> - `derive` пише поширені трейти за вас. `Display` ви пишете самі.
> - Позначка часу життя, як-от `'a`, зв’язує посилання на вході з посиланням на виході.
