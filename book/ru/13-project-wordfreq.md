<!-- i18n: source=ab0214e4 status=draft -->

# Проект: счётчик слов

<div class="lede">

Теперь вы знаете о Rust достаточно, чтобы написать настоящий инструмент. В этой главе мы напишем
`wordfreq` — программу для командной строки, которая читает текстовый файл и печатает самые частые
слова. Мы будем строить её маленькими шагами, проверим тестами и воспользуемся почти каждой идеей из
книги.

</div>

> **Что вы узнаете.**
>
> - Как планировать программу из небольших частей, которые легко проверить.
> - Как соединить в одной программе `HashMap`, `Vec`, замыкания (closures), `Result` и `?`.
> - Как читать аргументы командной строки, файлы и стандартный ввод (standard input).
> - Как тестировать логику отдельно от ввода и вывода.

## Что мы строим

**Терминал**

``` bash
wordfreq story.txt 3
```

**Вывод**

``` text
   8  the
   4  fox
   3  was
```

Первый аргумент — файл, второй — сколько слов показать. Если файл не указан, программа читает
стандартный ввод, так что её можно использовать и в конвейере (pipeline). Если не указано число, она
покажет пять слов.

Прежде чем писать код, разделите задачу на части. Это самая важная привычка в программировании:

1.  **Посчитать слова** в тексте. Для этого файлы не нужны, поэтому часть легко тестировать.
2.  **Выбрать самые частые** из подсчитанных.
3.  **Получить текст** из файла или из стандартного ввода.
4.  **Напечатать** результат и сообщить об ошибках.

Первые две части — чистая логика: на входе текст, на выходе данные. Остальные работают с внешним
миром. Мы держим их раздельно, чтобы логику можно было проверять без всяких файлов.

## Шаг 1: считаем слова

Создайте проект:

**Терминал**

``` bash
cargo new wordfreq
cd wordfreq
```

Откройте `src/main.rs`. Нам нужна функция, которая принимает текст и возвращает хеш-таблицу, где
каждому слову соответствует число его вхождений. Что считать словом? Не будем усложнять: разделим
текст по пробельным символам, уберём знаки препинания с обоих концов и не будем различать регистр.
Тогда `The`, `the,` и `THE!` — это одно и то же слово `the`.

> **Сначала предположите.**
>
> Прежде чем читать код, подумайте: какая коллекция из [главы 8](08-collections.md) подходит для
> задачи «посчитать, сколько раз встречается каждый элемент»? Какой её метод мы использовали для
> такой же работы?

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

**Вывод**

``` text
[("cat", 1), ("end", 1), ("hat", 1), ("the", 3)]
```

Прочитайте тело цикла как небольшую историю:

- `raw` — кусочек текста вроде `"HAT."`. Это `&str`, заимствованный из `text`, так что пока ничего
  не копируется.
- `trim_matches(...)` убирает символы с обоих концов. Замыкание `|c: char| !c.is_alphanumeric()`
  истинно для любого символа, который не является буквой или цифрой, например для знака препинания
  ([глава 11](11-closures-and-iterators.md)).
- `.to_lowercase()` создаёт новую `String`, которой мы владеем. Владеть ею нужно, потому что её
  будет хранить хеш-таблица.
- `if word.is_empty() { continue; }` пропускает «слово», состоявшее только из знаков препинания,
  например `...`.
- `*counts.entry(word).or_insert(0) += 1;` — строка подсчёта из [главы 8](08-collections.md). Здесь
  `word` **перемещается** в хеш-таблицу. После этой строки он нам больше не принадлежит ([глава
  4](04-ownership.md)).

Обратите внимание, что функция принимает `&str`, а не `String`. Она только читает текст, поэтому
заимствует его ([глава 5](05-borrowing.md)). Вызывающий код может передать литерал, `String`,
заимствованную через `&`, или часть строки.

## Шаг 2: выбираем самые частые

У `HashMap` нет порядка, поэтому мы превратим её в `Vec` пар и отсортируем его. Нам нужно, чтобы
первым шло слово с наибольшим числом вхождений, а слова с равным числом шли в алфавитном порядке:
так вывод всегда будет одним и тем же.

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

**Вывод**

``` text
   3  b
   2  a
```

Новая функция — `top_n`. Разберём её по частям.

- `counts: HashMap<...>` принимает хеш-таблицу **по значению**. Эта функция — последний, кто
  пользуется таблицей, поэтому она забирает владение, а `into_iter()` перемещает пары наружу, не
  копируя их.
- `.sort_by(|a, b| ...)` сортирует с помощью замыкания. `b.1.cmp(&a.1)` сравнивает числа вхождений,
  начиная с `b`, то есть меняет порядок на обратный, и самое большое число оказывается первым.
  `.then(...)` вступает в дело, только когда числа равны: тогда сравниваются слова, сначала `a`,
  потом `b`.
- `truncate(n)` обрезает список до не более чем `n` элементов. Если элементов меньше, ничего не
  происходит.

Пары — это кортежи `(String, usize)`. `.0` — слово, `.1` — число вхождений ([глава
2](02-values-and-variables.md)).

## Шаг 3: тестируем логику

Обе функции чистые, поэтому тесты для них писать легко. Мы добавим модуль с тестами в конец файла
([глава 12](12-modules-crates-tests.md)). Каждый тест вызывает функцию с небольшим входом и
проверяет ответ.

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

**Терминал**

``` bash
cargo test
```

**Вывод**

``` text
running 3 tests
test tests::counts_words_ignoring_case_and_punctuation ... ok
test tests::empty_text_has_no_words ... ok
test tests::top_n_sorts_by_count_then_name ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Всё зелёное. Средний тест — самый интересный: он проверяет случай, о котором легко забыть, — вход,
состоящий только из знаков препинания. Когда позже найдёте ошибку, сначала добавьте такой же тест.

## Шаг 4: файлы, аргументы и ошибки

Теперь внешний мир. Нужно прочитать аргументы командной строки, получить текст из файла или из
стандартного ввода и вежливо сообщить о проблемах. Каждое из этих действий может не удаться, поэтому
`main` будет возвращать `Result`, а мы будем использовать `?` ([глава 9](09-errors.md)).

Замените `main` на такую функцию:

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

Читайте медленно. Здесь много того, что вы уже знаете.

- `env::args()` даёт итератор по словам командной строки. Первое слово — имя самой программы,
  поэтому `.skip(1)` его отбрасывает. `args.next()` берёт следующее слово в виде `Option<String>`:
  `Some`, если пользователь его ввёл, и `None`, если нет.
- `match args.next() { Some(text) => text.parse()?, None => 5 }` читает необязательное число. Если
  пользователь ввёл не число, `?` возвращает ошибку из `main`. Если ничего не ввёл, берётся значение
  по умолчанию — 5.
- `match path { ... }` выбирает, откуда взять текст. `fs::read_to_string(path)?` читает весь файл в
  `String`, а `?` справляется с отсутствующим файлом. Если путь не указан,
  `io::read_to_string(io::stdin())?` читает всё, что подано на вход через конвейер.
- Цикл `for` печатает каждую пару. `{count:>4}` выравнивает число по правому краю в четырёх
  столбцах.
- `Ok(())` говорит: всё получилось, возвращать нечего.

Добавьте строки `use` в начало, и вот вся программа целиком:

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

Комментарии `///` — это *документационные комментарии* (doc comments): они описывают элемент,
который идёт следом, и инструменты могут превратить их в документацию.

## Шаг 5: пробуем

Создайте в папке проекта небольшой текстовый файл `story.txt`:

``` text
The fox jumped over the fence. The dog, the cat and the fox were friends.
Was the fox quick? The fox was very quick, and the dog was not.
```

Теперь запустите программу с числом, без числа и через конвейер:

**Терминал**

``` bash
cargo run -- story.txt 3
```

**Вывод**

``` text
   8  the
   4  fox
   3  was
```

(Знак `--` сообщает `cargo`, что всё, что идёт дальше, относится к *вашей* программе, а не к
`cargo`.)

**Терминал**

``` bash
cargo run -- story.txt
```

**Вывод**

``` text
   8  the
   4  fox
   3  was
   2  and
   2  dog
```

**Терминал**

``` bash
echo "to be or not to be" | cargo run --
```

**Вывод**

``` text
   2  be
   2  to
   1  not
   1  or
```

Слова с равным числом вхождений идут в алфавитном порядке, поэтому `be` стоит перед `to`, а `not` —
перед `or`. Это именно то поведение, которое мы проверяли тестом.

Теперь посмотрим, как выглядит ошибка: для неверного числа и для отсутствующего файла:

**Терминал**

``` bash
cargo run -- story.txt abc
cargo run -- missing.txt
```

**Вывод**

``` text
Error: ParseIntError { kind: InvalidDigit }
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

В обоих случаях программа завершается аккуратно: с сообщением и ненулевым кодом возврата, без
паники. Сообщения не очень дружелюбны, и их улучшение — хорошее первое задание для самостоятельной
работы (см. *Сделайте сами* ниже).

## Последние штрихи

Два инструмента делают ваш код похожим на код остальных. Запускайте их перед тем, как делиться
проектом:

**Терминал**

``` bash
cargo fmt
cargo clippy
```

`cargo fmt` форматирует код по стандарту. `cargo clippy` — это линтер (linter): он читает ваш код и
предлагает улучшения, часто с объяснением. Программа из этой главы проходит обе проверки без единого
замечания.

Когда нужна более быстрая программа, чтобы поделиться ею с другими, соберите её в релизном режиме:

**Терминал**

``` bash
cargo build --release
```

Результат лежит в `target/release/wordfreq`. Этот единственный файл можно скопировать на другой
компьютер того же типа (с той же операционной системой и тем же процессором) — устанавливать Rust
там не нужно.

## Оглянитесь на то, что вы использовали

Эта небольшая программа задействовала большую часть книги:

| Идея                             | Где она встретилась                                     | Глава |
|----------------------------------|---------------------------------------------------------|-------|
| Функции, `if`, `for`, `continue` | `count_words`                                           | 3     |
| Заимствование через `&str`       | параметр `text`                                         | 5     |
| Владение и перемещение           | `word` перемещается в хеш-таблицу, `counts` — в `top_n` | 4     |
| Кортежи                          | `(String, usize)`                                       | 2     |
| `HashMap`, `Vec`, `String`       | данные                                                  | 8     |
| `Option` и `match`               | аргументы                                               | 7     |
| `Result`, `?`, `Box<dyn Error>`  | `main`                                                  | 9     |
| Замыкания, сортировка            | `trim_matches`, `sort_by`                               | 11    |
| `mod tests`, `assert_eq!`        | тесты                                                   | 12    |

## Сделайте сами

> **Сделайте сами.**
>
> Выберите одно или несколько заданий и выполняйте их по одному, запуская тесты после каждого.
>
> 1.  **Более дружелюбная ошибка.** Если файл не удаётся открыть, печатайте
>     `could not read 'missing.txt'` вместо сырой ошибки. (Подсказка: примените `match` к
>     `fs::read_to_string(&path)` и вызовите `std::process::exit(1)` после печати в стандартный
>     поток ошибок через `eprintln!`.)
> 2.  **Минимальная длина.** Добавьте третий аргумент — минимальную длину слова — и игнорируйте
>     более короткие слова. Сначала напишите тест.
> 3.  **Покажите проценты.** Для каждого слова печатайте ещё и то, сколько процентов от всех слов
>     оно составляет. Для этого понадобится общее число слов.
> 4.  **Самые длинные слова.** Добавьте функцию `longest_words(counts, n)` и тест для неё.
> 5.  **Структура.** Замените кортежи на `struct WordCount { word: String, count: usize }` с
>     `#[derive(Debug, PartialEq)]`. Обновите тесты.

## Проверьте себя

> **Проверьте себя.**
>
> 1.  Почему `count_words` удобнее тестировать, чем `main`?
> 2.  Почему `count_words` принимает `&str`, а не `String`?
> 3.  Что делает `.then(...)` в замыкании для `sort_by`?
> 4.  Что означает `Ok(())` в конце `main`?
> 5.  Что произойдёт, если пользователь укажет несуществующий файл? Какая строка это решает?
> 6.  *Из [главы 5](05-borrowing.md):* Что значит, что функция заимствует значение?
> 7.  *Из [главы 4](04-ownership.md):* Можно ли после `*counts.entry(word).or_insert(0) += 1;`
>     по-прежнему использовать `word`? Почему да или почему нет?
>
> [Ответы — в конце книги.](answers.md#answers-13-project-wordfreq)

> **Итоги.**
>
> - Разделяйте программу на чистую логику (её легко тестировать) и ввод/вывод (его держите тонким).
> - Планируйте небольшими шагами и запускайте код после каждого.
> - `main` может возвращать `Result<(), Box<dyn Error>>`, чтобы `?` работал для файлов и чисел.
> - Тесты защищают логику. `cargo fmt` и `cargo clippy` поддерживают порядок в коде.
> - Теперь вы знаете основу Rust. В приложениях вас ждут справочник, шпаргалка, глоссарий и
>   следующие шаги.
