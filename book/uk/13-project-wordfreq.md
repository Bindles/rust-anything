<!-- i18n: source=ab0214e4 status=draft -->

# Проєкт: лічильник слів

<div class="lede">

Тепер ви знаєте достатньо Rust, щоб створити справжній інструмент. У цьому розділі ми напишемо
`wordfreq`: програму для командного рядка, яка читає текстовий файл і друкує найуживаніші слова. Ми
будуватимемо її маленькими кроками, протестуємо та використаємо майже кожну ідею з книги.

</div>

> **Що ви дізнаєтеся.**
>
> - Як планувати програму з невеликих частин, які легко тестувати.
> - Як поєднати `HashMap`, `Vec`, замикання, `Result` і `?` в одній програмі.
> - Як читати аргументи командного рядка, файли та стандартне введення.
> - Як тестувати логіку окремо від введення та виведення.

## Що ми будуємо

**Термінал**

``` bash
wordfreq story.txt 3
```

**Вивід**

``` text
   8  the
   4  fox
   3  was
```

Перший аргумент — це файл, а другий — скільки слів показати. Якщо файл не вказати, програма читає зі
стандартного введення (standard input), тож вона працює і в конвеєрі. Якщо не вказати кількість,
вона покаже п’ять слів.

Перш ніж писати код, розділіть роботу на частини. Це найважливіша звичка в програмуванні:

1.  **Порахувати слова** в тексті. Для цього не потрібні файли, тому це легко тестувати.
2.  **Вибрати кілька перших** за підрахунками.
3.  **Отримати текст** з файлу або зі стандартного введення.
4.  **Надрукувати** результат і повідомити про помилки.

Перші дві частини — це чиста логіка: текст на вході, дані на виході. Решта торкається зовнішнього
світу. Ми тримаємо їх окремо, щоб логіку можна було тестувати без жодних файлів.

## Крок 1: порахуйте слова

Створіть проєкт:

**Термінал**

``` bash
cargo new wordfreq
cd wordfreq
```

Відкрийте `src/main.rs`. Нам потрібна функція, яка приймає текст і повертає хеш-таблицю (map) з
кожного слова в кількість його появ. Що вважати словом? Зробімо просто: розбити за пробільними
символами, прибрати розділові знаки з обох кінців і не зважати на регістр. Отже, `The`, `the,` і
`THE!` — це все `the`.

> **Спершу передбачте.**
>
> Перш ніж читати код, подумайте: яка колекція з [розділу 8](08-collections.md) підходить для
> завдання «порахувати, скільки разів з’являється кожна річ»? Який її метод ми використовували для
> такої самої роботи?

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let counts = count_words("The cat, the HAT. The end!");
    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    println!("{:?}", words);
}
```

**Вивід**

``` text
[("cat", 1), ("end", 1), ("hat", 1), ("the", 3)]
```

Прочитайте тіло циклу як невелику історію:

- `raw` — це шматок тексту на кшталт `"HAT."`. Це `&str`, позичений із `text`, тож поки що нічого не
  копіюється.
- `trim_matches(...)` прибирає символи з обох кінців. Замикання `|c: char| !c.is_alphanumeric()`
  істинне для будь-якого символу, що не є літерою чи цифрою, наприклад для розділового знака
  ([розділ 11](11-closures-and-iterators.md)).
- `.to_lowercase()` створює новий `String`, яким ми володіємо. Володіти ним потрібно, бо хеш-таблиця
  його зберігатиме.
- `if word.is_empty() { continue; }` пропускає «слово», що складалося лише з розділових знаків,
  як-от `...`.
- `*counts.entry(word).or_insert(0) += 1;` — це рядок підрахунку з [розділу 8](08-collections.md).
  Тут `word` **переміщується** в хеш-таблицю. Після цього рядка воно вже не наше ([розділ
  4](04-ownership.md)).

Зверніть увагу: функція приймає `&str`, а не `String`. Вона лише читає текст, тому позичає його
([розділ 5](05-borrowing.md)). Викликати її можна з літералом, із `String`, позиченим через `&`, або
з частиною рядка.

## Крок 2: виберіть кілька перших

У `HashMap` немає порядку, тому ми перетворюємо її на `Vec` пар і сортуємо його. Ми хочемо, щоб
найбільша кількість ішла першою, а для однакових кількостей слова йшли в алфавітному порядку (від A
до Z), щоб вивід завжди був однаковий.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() {
    let counts = count_words("b a b c a b");
    for (word, count) in top_n(counts, 2) {
        println!("{count:>4}  {word}");
    }
}
```

**Вивід**

``` text
   3  b
   2  a
```

Нова функція — `top_n`. Погляньмо на її частини.

- `counts: HashMap<...>` приймає хеш-таблицю **за значенням**. Ця функція — останній користувач
  хеш-таблиці, тож вона отримує володіння, а `into_iter()` переміщує пари назовні без копіювання.
- `.sort_by(|a, b| ...)` сортує за допомогою замикання. `b.1.cmp(&a.1)` порівнює кількості, ставлячи
  `b` першим, що обертає порядок, тож найбільша кількість іде першою. `.then(...)` спрацьовує тільки
  тоді, коли кількості рівні, і тоді порівнює слова: `a` перед `b`.
- `truncate(n)` обрізає список до щонайбільше `n` елементів. Якщо їх менше, нічого не робить.

Пари — це кортежі `(String, usize)`. `.0` — це слово, а `.1` — кількість ([розділ
2](02-values-and-variables.md)).

## Крок 3: протестуйте логіку

Обидві функції чисті, тому тести писати легко. Додаємо модуль із тестами внизу ([розділ
12](12-modules-crates-tests.md)). Кожен тест викликає функцію з невеликим входом і перевіряє
відповідь.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

**Термінал**

``` bash
cargo test
```

**Вивід**

``` text
running 3 tests
test tests::counts_words_ignoring_case_and_punctuation ... ok
test tests::empty_text_has_no_words ... ok
test tests::top_n_sorts_by_count_then_name ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Усе зелене. Середній тест — найцікавіший: він перевіряє випадок, який легко забути, — вхід, що
складається лише з розділових знаків. Коли пізніше знайдете помилку, спершу додайте такий тест.

## Крок 4: файли, аргументи й помилки

Тепер зовнішній світ. Нам потрібно прочитати аргументи командного рядка, отримати текст із файлу або
зі стандартного введення й ввічливо повідомити про проблеми. Кожна з цих дій може зазнати невдачі,
тому ми повертаємо `Result` з `main` і використовуємо `?` ([розділ 9](09-errors.md)).

Замініть `main` на цю версію:

**src/main.rs**

``` rust
fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}
```

Читайте повільно. Тут багато знайомого.

- `env::args()` дає ітератор по словах командного рядка. Перше з них — назва самої програми, тому
  `.skip(1)` його відкидає. `args.next()` бере наступне як `Option<String>`: `Some`, якщо користувач
  його ввів, і `None`, якщо ні.
- `match args.next() { Some(text) => text.parse()?, None => 5 }` читає необов’язкову кількість. Якщо
  користувач ввів щось, що не є числом, `?` повертає помилку з `main`. Якщо не ввів нічого, значення
  за замовчуванням — 5.
- `match path { ... }` вибирає, звідки брати текст. `fs::read_to_string(path)?` читає весь файл у
  `String`, а `?` обробляє відсутній файл. Якщо файл не вказано, `io::read_to_string(io::stdin())?`
  читає все, що надійшло через конвеєр.
- Цикл `for` друкує кожну пару. `{count:>4}` вирівнює кількість праворуч у чотири колонки.
- `Ok(())` означає: усе вдалося, і повертати нічого.

Додайте рядки `use` угорі, і ось уся програма:

**src/main.rs**

``` rust
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs;
use std::io;

/// Counts how many times each word appears. Words are lower-cased and
/// stripped of punctuation at both ends.
fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// The `n` most common words, most common first. Ties are sorted A to Z.
fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

Коментарі `///` — це *документаційні коментарі*: вони описують елемент під собою, і інструменти
можуть перетворити їх на документацію.

## Крок 5: спробуйте

Створіть невеликий текстовий файл `story.txt` у теці проєкту:

``` text
The fox jumped over the fence. The dog, the cat and the fox were friends.
Was the fox quick? The fox was very quick, and the dog was not.
```

Тепер запустіть програму з кількістю, без неї та через конвеєр:

**Термінал**

``` bash
cargo run -- story.txt 3
```

**Вивід**

``` text
   8  the
   4  fox
   3  was
```

(`--` повідомляє `cargo`, що все після нього належить *вашій* програмі, а не `cargo`.)

**Термінал**

``` bash
cargo run -- story.txt
```

**Вивід**

``` text
   8  the
   4  fox
   3  was
   2  and
   2  dog
```

**Термінал**

``` bash
echo "to be or not to be" | cargo run --
```

**Вивід**

``` text
   2  be
   2  to
   1  not
   1  or
```

Однакові кількості сортуються від A до Z, тому `be` стоїть перед `to`, а `not` — перед `or`. Саме
таку поведінку ми й тестували.

Тепер подивімося, як виглядає помилка: для хибної кількості та для відсутнього файлу:

**Термінал**

``` bash
cargo run -- story.txt abc
cargo run -- missing.txt
```

**Вивід**

``` text
Error: ParseIntError { kind: InvalidDigit }
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

В обох випадках програма завершується чисто: з повідомленням і ненульовим кодом виходу, і нічого не
панікує. Повідомлення не дуже дружні, і це хороше перше покращення, яке варто зробити самостійно
(див. *Зробіть самі* нижче).

## Останні штрихи

Два інструменти роблять ваш код схожим на код усіх інших. Запускайте їх, перш ніж ділитися проєктом:

**Термінал**

``` bash
cargo fmt
cargo clippy
```

`cargo fmt` форматує ваш код за стандартом. `cargo clippy` — це лінтер: він читає ваш код і пропонує
покращення, часто з поясненням. Програма з цього розділу проходить обидва без жодного повідомлення.

Коли вам потрібна швидша програма, щоб поділитися нею з іншими, зберіть її в режимі випуску:

**Термінал**

``` bash
cargo build --release
```

Результат лежить у `target/release/wordfreq`. Цей один файл можна скопіювати на інший комп’ютер
такого самого типу (та сама операційна система й процесор), і Rust там встановлювати не потрібно.

## Озирніться на те, що ви використали

Ця маленька програма використала значну частину книги:

| Ідея                             | Де вона з’явилася                                        | Розділ |
|----------------------------------|----------------------------------------------------------|--------|
| Функції, `if`, `for`, `continue` | `count_words`                                            | 3      |
| Позичання через `&str`           | параметр `text`                                          | 5      |
| Володіння та переміщення         | `word` переміщується в хеш-таблицю, `counts` — у `top_n` | 4      |
| Кортежі                          | `(String, usize)`                                        | 2      |
| `HashMap`, `Vec`, `String`       | дані                                                     | 8      |
| `Option` і `match`               | аргументи                                                | 7      |
| `Result`, `?`, `Box<dyn Error>`  | `main`                                                   | 9      |
| Замикання, сортування            | `trim_matches`, `sort_by`                                | 11     |
| `mod tests`, `assert_eq!`        | тести                                                    | 12     |

## Зробіть самі

> **Зробіть самі.**
>
> Виберіть одне або кілька завдань і виконуйте їх по одному, запускаючи тести після кожного.
>
> 1.  **Дружніша помилка.** Якщо файл не вдається відкрити, надрукуйте
>     `could not read 'missing.txt'` замість сирої помилки. (Підказка: застосуйте `match` до
>     `fs::read_to_string(&path)` і `std::process::exit(1)` після друку у стандартний потік помилок
>     через `eprintln!`.)
> 2.  **Мінімальна довжина.** Додайте третій аргумент — мінімальну довжину слова — і ігноруйте
>     коротші слова. Спершу напишіть тест.
> 3.  **Покажіть відсоток.** Для кожного слова друкуйте також, скільки відсотків усіх слів воно
>     становить. Вам знадобиться загальна кількість.
> 4.  **Найдовші слова.** Додайте функцію `longest_words(counts, n)` і тест до неї.
> 5.  **Структура.** Замініть кортежі на `struct WordCount { word: String, count: usize }` з
>     `#[derive(Debug, PartialEq)]`. Оновіть тести.

## Перевірте себе

> **Перевірте себе.**
>
> 1.  Чому `count_words` — добра функція для тестування, порівняно з `main`?
> 2.  Чому `count_words` приймає `&str`, а не `String`?
> 3.  Що робить `.then(...)` у замиканні `sort_by`?
> 4.  Що означає `Ok(())` наприкінці `main`?
> 5.  Що станеться, якщо користувач передасть файл, якого не існує? Який рядок це вирішує?
> 6.  *З [розділу 5](05-borrowing.md):* Що означає, що функція позичає значення?
> 7.  *З [розділу 4](04-ownership.md):* Чи можна ще використовувати `word` після
>     `*counts.entry(word).or_insert(0) += 1;`? Чому так або чому ні?
>
> [Відповіді — в кінці книги.](answers.md#answers-13-project-wordfreq)

> **Підсумок.**
>
> - Розділяйте програму на чисту логіку (її легко тестувати) і введення/виведення (тримайте його
>   тонким).
> - Плануйте малими кроками й запускайте код після кожного.
> - `main` може повертати `Result<(), Box<dyn Error>>`, щоб `?` працював для файлів і чисел.
> - Тести захищають логіку. `cargo fmt` і `cargo clippy` тримають код охайним.
> - Тепер ви знаєте основу Rust. Додатки дають вам польовий путівник, шпаргалку, глосарій і подальші
>   кроки.
