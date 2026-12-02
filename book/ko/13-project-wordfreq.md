<!-- i18n: source=ab0214e4 status=draft -->

# 프로젝트: 단어 세기

<div class="lede">

이제 실제로 쓸 만한 도구를 만들 수 있을 만큼 Rust를 알게 되었습니다. 이 장에서 작성할 프로그램은
`wordfreq`입니다. 텍스트 파일을 읽어서 가장 자주 나오는 단어를 출력하는 명령줄 프로그램입니다. 작은
단계로 나누어 만들고, 테스트하고, 이 책의 거의 모든 개념을 사용합니다.

</div>

> **배울 내용.**
>
> - 프로그램을 작고 테스트하기 쉬운 조각으로 나누어 계획하는 방법.
> - `HashMap`, `Vec`, 클로저, `Result`, `?` 연산자를 한 프로그램에서 함께 쓰는 방법.
> - 명령줄 인자, 파일, 표준 입력을 읽는 방법.
> - 입출력과 따로 떼어서 로직을 테스트하는 방법.

## 무엇을 만드는가

**터미널**

``` bash
wordfreq story.txt 3
```

**출력**

``` text
   8  the
   4  fox
   3  was
```

첫 번째 인자는 파일이고, 두 번째 인자는 보여 줄 단어의 개수입니다. 파일을 주지 않으면 프로그램은
표준 입력(standard input)에서 읽으므로, 파이프라인에서도 쓸 수 있습니다. 개수를 주지 않으면 다섯
개를 보여 줍니다.

코드를 쓰기 전에 먼저 일을 조각으로 나눕니다. 이것은 프로그래밍에서 가장 중요한 습관입니다:

1.  텍스트의 **단어를 셉니다**. 파일이 필요 없으므로 테스트하기 쉽습니다.
2.  센 결과에서 **상위 몇 개를 고릅니다**.
3.  파일이나 표준 입력에서 **텍스트를 가져옵니다**.
4.  결과를 **출력하고**, 에러를 알립니다.

처음 두 조각은 순수한 로직입니다. 텍스트가 들어가면 데이터가 나옵니다. 나머지 조각은 바깥 세계와
맞닿아 있습니다. 둘을 따로 떼어 두면, 파일 없이도 로직을 테스트할 수 있습니다.

## 1단계: 단어 세기

프로젝트를 시작합니다:

**터미널**

``` bash
cargo new wordfreq
cd wordfreq
```

`src/main.rs` 파일을 엽니다. 텍스트를 받아서 각 단어와 그 단어가 나온 횟수를 짝지은 맵을 돌려주는
함수가 필요합니다. 무엇을 단어로 보아야 합니까? 단순하게 정합니다. 공백을 기준으로 나누고, 양 끝의
문장 부호를 지우고, 대소문자는 무시합니다. 그러면 `The`, `the,`, `THE!` 모두 `the`가 됩니다.

> **먼저 예측해 보세요.**
>
> 코드를 읽기 전에 생각해 보세요. [8](08-collections.md)장에서 배운 컬렉션 중에서 “각각이 몇 번
> 나오는지 세기”에 알맞은 것은 무엇입니까? 같은 일에 그 컬렉션의 어떤 메서드를 썼습니까?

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

**출력**

``` text
[("cat", 1), ("end", 1), ("hat", 1), ("the", 3)]
```

반복문의 본문을 이야기처럼 읽어 봅니다:

- `raw`는 `"HAT."` 같은 텍스트 조각입니다. `text`에서 빌린 `&str` 값이라서, 아직 아무것도 복사되지
  않았습니다.
- `trim_matches(...)` 메서드는 양 끝에서 문자를 지웁니다. `|c: char| !c.is_alphanumeric()` 클로저는
  글자도 숫자도 아닌 모든 문자, 예를 들어 문장 부호에 대해
  참입니다([11](11-closures-and-iterators.md)장).
- `.to_lowercase()` 메서드는 소유권을 가진 새 `String`을 만듭니다. 맵이 이 값을 저장할 것이므로
  우리가 소유해야 합니다.
- `if word.is_empty() { continue; }` 구문은 `...`처럼 문장 부호뿐인 “단어”를 건너뜁니다.
- `*counts.entry(word).or_insert(0) += 1;` 줄은 [8](08-collections.md)장에서 본 세기 줄입니다.
  여기서 `word`는 맵 안으로 **이동**됩니다. 이 줄 다음부터는 더 이상 우리 것이
  아닙니다([4](04-ownership.md)장).

함수가 `String`이 아니라 `&str` 타입을 받는다는 점을 눈여겨보세요. 함수는 텍스트를 읽기만 하므로
빌립니다([5](05-borrowing.md)장). 호출하는 쪽은 리터럴이나 `&`로 빌린 `String`, 또는 그 일부를 넘길
수 있습니다.

## 2단계: 상위 몇 개 고르기

`HashMap`에는 순서가 없으므로, 쌍의 `Vec`으로 바꾼 뒤 그것을 정렬합니다. 가장 큰 횟수가 맨 앞에 오게
하고, 횟수가 같으면 단어를 A부터 Z 순으로 두어서 출력이 항상 같게 합니다.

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

**출력**

``` text
   3  b
   2  a
```

새 함수는 `top_n`입니다. 부분별로 살펴봅니다.

- `counts: HashMap<...>` 매개변수는 맵을 **값으로** 받습니다. 이 함수가 맵의 마지막 사용자이므로
  소유권을 가져가며, `into_iter()` 메서드는 쌍을 복사하지 않고 맵 밖으로 이동합니다.
- `.sort_by(|a, b| ...)` 메서드는 클로저로 정렬합니다. `b.1.cmp(&a.1)` 식은 `b`를 먼저 두고 횟수를
  비교하므로 순서가 뒤집혀서 가장 큰 횟수가 맨 앞에 옵니다. `.then(...)` 메서드는 횟수가 같을 때만
  쓰이며, 그때는 `a`가 `b`보다 앞서도록 단어를 비교합니다.
- `truncate(n)` 메서드는 목록을 최대 `n`개 항목으로 자릅니다. 항목이 그보다 적으면 아무 일도 하지
  않습니다.

쌍은 `(String, usize)` 튜플입니다. `.0` 위치에는 단어가, `.1` 위치에는 횟수가 들어
있습니다([2](02-values-and-variables.md)장).

## 3단계: 로직 테스트하기

두 함수는 모두 순수하므로 테스트하기 쉽습니다. 맨 아래에 테스트 모듈을
추가합니다([12](12-modules-crates-tests.md)장). 각 테스트는 작은 입력으로 함수를 호출하고 답을
확인합니다.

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

**터미널**

``` bash
cargo test
```

**출력**

``` text
running 3 tests
test tests::counts_words_ignoring_case_and_punctuation ... ok
test tests::empty_text_has_no_words ... ok
test tests::top_n_sorts_by_count_then_name ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

모두 초록색입니다. 가운데 테스트가 흥미로운데, 잊기 쉬운 경우인 문장 부호로만 이루어진 입력을
확인하기 때문입니다. 나중에 버그를 찾으면 먼저 이런 테스트를 추가하세요.

## 4단계: 파일, 인자, 에러

이제 바깥 세계를 다룹니다. 명령줄 인자를 읽고, 파일이나 표준 입력에서 텍스트를 가져오고, 문제가
생기면 정중하게 알려야 합니다. 이들은 모두 실패할 수 있으므로, `main`에서 `Result`를 반환하고 `?`
연산자를 사용합니다([9](09-errors.md)장).

`main`을 다음 코드로 바꿉니다:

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

천천히 읽어 보세요. 이미 아는 것이 많이 쓰였습니다.

- `env::args()` 함수는 명령줄의 단어들을 차례로 내주는 반복자를 줍니다. 첫 번째는 프로그램 자신의
  이름이므로 `.skip(1)` 호출로 버립니다. `args.next()` 호출은 다음 단어를 `Option<String>`으로
  가져옵니다. 사용자가 입력했으면 `Some`, 입력하지 않았으면 `None`입니다.
- `match args.next() { Some(text) => text.parse()?, None => 5 }` 구문은 선택 사항인 개수를 읽습니다.
  사용자가 숫자가 아닌 것을 입력했으면 `?` 연산자가 그 에러를 `main`에서 반환합니다. 아무것도
  입력하지 않았으면 기본값은 5입니다.
- `match path { ... }` 구문은 텍스트를 어디에서 가져올지 고릅니다. `fs::read_to_string(path)?`
  호출은 파일 전체를 `String`으로 읽고, `?` 연산자는 파일이 없는 경우를 처리합니다. 파일을 주지
  않았다면 `io::read_to_string(io::stdin())?` 호출이 파이프로 들어오는 모든 내용을 읽습니다.
- `for` 반복문은 각 쌍을 출력합니다. `{count:>4}` 서식은 횟수를 네 칸에 맞춰 오른쪽 정렬합니다.
- `Ok(())` 값은 “모든 것이 잘 동작했고, 돌려줄 것은 없다”는 뜻입니다.

맨 위에 `use` 줄을 추가하면 전체 프로그램은 다음과 같습니다:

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

`///` 주석은 *문서 주석*(doc comment)입니다. 바로 아래에 있는 항목을 설명하며, 도구가 이것을 문서로
바꿔 줄 수 있습니다.

## 5단계: 실행해 보기

프로젝트 폴더에 이름이 `story.txt`인 작은 텍스트 파일을 만듭니다:

``` text
The fox jumped over the fence. The dog, the cat and the fox were friends.
Was the fox quick? The fox was very quick, and the dog was not.
```

이제 개수를 주고, 주지 않고, 파이프로 연결해서 실행해 봅니다:

**터미널**

``` bash
cargo run -- story.txt 3
```

**출력**

``` text
   8  the
   4  fox
   3  was
```

(`--` 기호는 그 뒤에 오는 것이 `cargo`가 아니라 *내* 프로그램에 속한다고 `cargo`에게 알려 줍니다.)

**터미널**

``` bash
cargo run -- story.txt
```

**출력**

``` text
   8  the
   4  fox
   3  was
   2  and
   2  dog
```

**터미널**

``` bash
echo "to be or not to be" | cargo run --
```

**출력**

``` text
   2  be
   2  to
   1  not
   1  or
```

동점은 A부터 Z 순으로 정렬되므로 `be`가 `to`보다 앞에 오고, `not`이 `or`보다 앞에 옵니다. 이것이
우리가 테스트한 동작입니다.

이제 잘못된 개수와 없는 파일에서 에러가 어떻게 보이는지 확인해 봅니다:

**터미널**

``` bash
cargo run -- story.txt abc
cargo run -- missing.txt
```

**출력**

``` text
Error: ParseIntError { kind: InvalidDigit }
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

둘 다 메시지와 0이 아닌 종료 코드(exit code)와 함께 깔끔하게 실패하며, 패닉에 빠지는 일은 없습니다.
메시지가 그리 친절하지 않으므로, 직접 개선해 보기에 좋은 첫 과제입니다(아래 *만들어 보기* 참고).

## 마무리 손질

도구 두 가지가 내 코드를 다른 사람들의 코드와 같은 모양으로 만들어 줍니다. 프로젝트를 공유하기 전에
실행하세요:

**터미널**

``` bash
cargo fmt
cargo clippy
```

`cargo fmt`는 코드를 표준 형식으로 정리해 줍니다. `cargo clippy`는 린터(linter)로, 코드를 읽고
개선할 점을 제안하며 이유까지 설명해 줄 때가 많습니다. 이 장의 프로그램은 두 도구를 아무 메시지 없이
통과합니다.

다른 사람과 공유할 더 빠른 프로그램이 필요하면 릴리스 모드로 빌드합니다:

**터미널**

``` bash
cargo build --release
```

결과물은 `target/release/wordfreq`에 있습니다. 이 파일 하나를 같은 종류(같은 운영 체제와 같은 CPU)의
다른 컴퓨터로 복사하면, Rust가 설치되어 있지 않아도 실행됩니다.

## 사용한 것 돌아보기

이 작은 프로그램은 책의 큰 부분을 사용했습니다:

| 개념                            | 나온 곳                                      | 장  |
|---------------------------------|----------------------------------------------|-----|
| 함수, `if`, `for`, `continue`   | `count_words`                                | 3   |
| `&str` 타입으로 빌리기          | `text` 매개변수                              | 5   |
| 소유권과 이동                   | `word`가 맵으로, `counts`가 `top_n`으로 이동 | 4   |
| 튜플                            | `(String, usize)`                            | 2   |
| `HashMap`, `Vec`, `String`      | 데이터                                       | 8   |
| `Option`과 `match`              | 인자                                         | 7   |
| `Result`, `?`, `Box<dyn Error>` | `main`                                       | 9   |
| 클로저, 정렬                    | `trim_matches`, `sort_by`                    | 11  |
| `mod tests`, `assert_eq!`       | 테스트                                       | 12  |

## 만들어 보기

> **만들어 보기.**
>
> 하나 이상을 골라 한 번에 하나씩 하고, 매번 테스트를 실행하세요.
>
> 1.  **더 친절한 에러.** 파일을 열 수 없으면 원래의 에러 대신 `could not read 'missing.txt'`
>     메시지를 출력하세요. (힌트: `fs::read_to_string(&path)`에 `match`를 쓰고, `eprintln!` 매크로로
>     표준 에러에 출력한 뒤 `std::process::exit(1)` 호출을 덧붙이세요.)
> 2.  **최소 길이.** 세 번째 인자로 단어의 최소 길이를 받아서, 그보다 짧은 단어는 무시하세요.
>     테스트를 먼저 쓰세요.
> 3.  **백분율 보여 주기.** 각 단어가 전체 단어의 몇 퍼센트인지도 함께 출력하세요. 전체 단어 수가
>     필요합니다.
> 4.  **가장 긴 단어.** `longest_words(counts, n)` 함수와 그 테스트를 추가하세요.
> 5.  **구조체.** 튜플을 `struct WordCount { word: String, count: usize }` 구조체로 바꾸고,
>     `#[derive(Debug, PartialEq)]` 표시를 붙이세요. 테스트를 고치세요.

## 스스로 확인

> **스스로 확인.**
>
> 1.  `main`에 비해 `count_words`는 왜 테스트하기 좋은 함수입니까?
> 2.  `count_words`는 왜 `String`이 아니라 `&str` 타입을 받습니까?
> 3.  `sort_by` 클로저에서 `.then(...)` 호출은 무엇을 합니까?
> 4.  `main`의 끝에 있는 `Ok(())` 값은 무슨 뜻입니까?
> 5.  사용자가 존재하지 않는 파일을 넘기면 어떻게 됩니까? 어느 줄이 그것을 결정합니까?
> 6.  *[5](05-borrowing.md)장에서:* 함수가 값을 빌린다는 것은 무슨 뜻입니까?
> 7.  *[4](04-ownership.md)장에서:* `*counts.entry(word).or_insert(0) += 1;` 줄 다음에도 `word`를 쓸
>     수 있습니까? 그 이유는 무엇입니까?
>
> [정답은 책 끝에 있습니다.](answers.md#answers-13-project-wordfreq)

> **정리.**
>
> - 프로그램을 순수한 로직(테스트하기 쉽습니다)과 입출력(얇게 유지합니다)으로 나누세요.
> - 작은 단계로 계획하고, 단계마다 코드를 실행해 보세요.
> - `main`은 `Result<(), Box<dyn Error>>` 타입을 반환할 수 있어서, 파일과 숫자에도 `?` 연산자를 쓸
>   수 있습니다.
> - 테스트는 로직을 지켜 줍니다. `cargo fmt`와 `cargo clippy`는 코드를 깔끔하게 유지해 줍니다.
> - 이제 Rust의 핵심을 알게 되었습니다. 부록에는 컴파일러 에러 안내서, 치트 시트, 용어집, 다음
>   단계가 담겨 있습니다.
