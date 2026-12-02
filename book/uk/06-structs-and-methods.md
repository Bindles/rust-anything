<!-- i18n: source=c739cd00 status=draft -->

# Структури і методи

<div class="lede">

Чисел і тексту більшості програм замало. Банківський рахунок має власника й баланс. Книжка має назву
й кількість сторінок. *Структура* дозволяє згрупувати пов’язані значення під одним іменем і дати їм
поведінку.

</div>

> **Що ви дізнаєтеся.**
>
> - Як визначити структуру (struct) і створювати її значення.
> - Як надрукувати структуру для налагодження.
> - Як додавати методи (methods) й асоційовані функції (associated functions) за допомогою `impl`.
> - Як `&self`, `&mut self` і `self` пов’язані з володінням і позичанням.

## Групування даних у структурі

**Структура** — це тип, який ви проєктуєте самі. Ви перелічуєте її **поля** (fields), кожне з іменем
і типом.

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

**Вивід**

``` text
The Rust Programming Language has 560 pages
finished? false
```

Значення створюють, записавши ім’я структури й давши кожному полю значення, у будь-якому порядку. До
поля звертаються через крапку.

Щоб змінити поле, уся змінна має бути `mut`. Rust не дозволяє позначити змінюваними окремі поля.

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

**Вивід**

``` text
Dune (412 pages) finished: true
```

Коли змінна має те саме ім’я, що й поле, ім’я можна записати один раз. Це *скорочена ініціалізація
полів* (field init shorthand):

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

**Вивід**

``` text
(3, 4)
```

### Структура володіє своїми полями

Структура *володіє* значеннями всередині себе. `Book` вище володіє своїм рядком `title`. Коли `Book`
скидається, `title` скидається разом із ним. Діють усі правила з [розділу 4](04-ownership.md):
переміщення структури переміщує все, що в ній, а структура є `Copy` лише тоді, коли ви про це
попросите і кожне її поле — `Copy`.

## Друк структури

Якщо спробувати `println!("{}", book)`, воно не скомпілюється, бо Rust не знає, як ви хочете
показувати `Book`. Для налагодження додайте один рядок над структурою: `#[derive(Debug)]`. Він
просить компілятор написати код за вас. Потім користуйтеся `{:?}` або `{:#?}` — версією, розкладеною
на багато рядків.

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

**Вивід**

``` text
Book { title: "Dune", pages: 412 }
Book {
    title: "Dune",
    pages: 412,
}
Dune / 412
```

## Методи

**Метод** — це функція, що належить структурі. Методи пишуть усередині блоку `impl` (скорочення від
*implementation*, «реалізація»). Першим параметром методу завжди є `self`, який означає значення, на
якому метод викликають.

> **Спершу передбачте.**
>
> У цьому коді є метод `area`. Перш ніж запускати, визначте, що він надрукує. Погляньте на три
> способи, якими записано `self`. Що, на вашу думку, означає кожен із них?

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

**Вивід**

``` text
area = 1500
can hold small? true
after grow: 35 x 55
```

Метод викликають через крапку: `big.area()`. Rust сам передає `big` як `self`. Три форми `self` — це
правила володіння в новому вигляді:

| Запис       | Значення                                               | Розділ |
|-------------|--------------------------------------------------------|--------|
| `&self`     | Позичити значення, щоб його **прочитати**.             | 5      |
| `&mut self` | Позичити значення, щоб його **змінити**.               | 5      |
| `self`      | **Забрати** значення. Той, хто викликає, його втрачає. | 4      |

Більшість методів використовують `&self`. `&mut self` беріть, коли метод змінює значення, а `self` —
рідко: наприклад, коли метод перетворює значення на щось інше.

## Асоційовані функції

Функція в блоці `impl` **без** `self` — це *асоційована функція*. Її викликають через `::` і ім’я
типу. Типовий приклад — функція, що створює значення, яку часто називають `new`. Одну з них ви вже
використовували: `String::from`.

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

**Вивід**

``` text
Rectangle { width: 3, height: 4 } Rectangle { width: 5, height: 5 }
3 x 5
```

Блоків `impl` може бути скільки завгодно. Вони корисні для групування пов’язаних функцій.

> **Прийшли з іншої мови?.**
>
> - **Python:** `&self` схоже на `self`, але Rust позначає, чи метод читає значення, змінює його чи
>   поглинає. Немає `__init__`: структуру створюють, вказавши її поля, а `new` — лише домовленість.
> - **JavaScript і Java:** у Rust немає класів і наслідування. Структура зберігає дані, а `impl`
>   додає методи. Для спільної поведінки різних типів ви користуватиметеся *трейтами* в [розділі
>   10](10-traits-and-generics.md).
> - **C і C++:** структура схожа на структуру C, а `impl` — на функції-члени. Прихованого вказівника
>   немає: `&self` записано явно.

## Кортежні структури

Структура може мати й безіменні поля — це кортежна структура (tuple struct). Вона зручна, коли ім’я
для цілого корисне, а імена для частин — ні.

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

**Вивід**

``` text
2.5 m
rgb(255, 165, 0)
```

`Meters` і звичайний `f64` — різні типи, тому не можна передати просте число там, де очікують
відстань.

## Розставте рядки по порядку

> **Розставте рядки по порядку.**
>
> Ця програма визначає `Counter` із методом `increment`, а потім користується ним. Розставте рядки
> по порядку.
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

## Спробуйте

> **Спробуйте.**
>
> 1.  Додайте `#[derive(Debug)]` до `Book` і надрукуйте його через `{:#?}`.
> 2.  Додайте до `Book` метод `fn is_long(&self) -> bool`, що повертає `true`, якщо сторінок більше
>     500.
> 3.  Зробіть так, щоб `grow` приймав `&self` замість `&mut self`, і прочитайте помилку.
> 4.  Додайте до `Book` метод `fn finish(&mut self)`, який встановлює `finished` у `true`.

## Зробіть самі

> **Зробіть самі.**
>
> Створіть структуру `BankAccount` з полями `owner: String` і `balance: i64`.
>
> - `BankAccount::new(owner: &str) -> BankAccount` починає з `0`. (Скористайтеся
>   `owner.to_string()`.)
> - `deposit(&mut self, amount: i64)` додає до балансу.
> - `withdraw(&mut self, amount: i64) -> bool` віднімає й повертає `true` лише тоді, коли грошей
>   достатньо. Інакше нічого не змінює й повертає `false`.
> - `describe(&self) -> String` повертає текст на кшталт `Ada: 80`. (Скористайтеся
>   `format!("{}: {}", ...)`, який працює як `println!`, але повертає `String`.)
>
> Створіть рахунок, зробіть кілька внесків і одне невдале зняття та надрукуйте результати.

## Перевірте себе

> **Перевірте себе.**
>
> 1.  Чим метод відрізняється від асоційованої функції?
> 2.  Які є три форми першого параметра і що кожна означає для володіння?
> 3.  Що треба додати над структурою, щоб запрацювало `{:?}`?
> 4.  Чи можна зробити змінюваним лише одне поле структури?
> 5.  *З [розділу 5](05-borrowing.md):* Чому не можна викликати `big.grow(5)`, якщо `big` створено
>     звичайним `let`?
> 6.  *З [розділу 4](04-ownership.md):* Якщо функція приймає `book: Book` за значенням, що станеться
>     з вашою змінною?
>
> [Відповіді — в кінці книги.](answers.md#answers-06-structs-and-methods)

> **Підсумок.**
>
> - Структура групує іменовані поля в один тип. Вона володіє тим, що в ній.
> - `#[derive(Debug)]` дозволяє друкувати її через `{:?}` і `{:#?}`.
> - Методи живуть у блоках `impl`. `&self` читає, `&mut self` змінює, `self` поглинає.
> - Функції без `self`, як-от `new`, викликають через `::`.
