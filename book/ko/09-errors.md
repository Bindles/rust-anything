<!-- i18n: source=ea6859c1 status=draft -->

# 에러 처리

<div class="lede">

일은 잘못되기 마련입니다. 파일이 없고, 사용자가 숫자를 넣어야 할 자리에 “forty”라고 입력하고,
네트워크 호출이 실패합니다. Rust는 이런 일을 함수 타입의 일부로 다루기 때문에 잊어버릴 수가
없습니다. 이 장에서 그 방법을 알아봅니다.

</div>

> **배울 내용.**
>
> - 버그(패닉)와 예상할 수 있는 실패(`Result`)는 어떻게 다른지.
> - `Result<T, E>`는 어떻게 동작하고, `match`로 어떻게 처리하는지.
> - `?` 연산자가 에러를 호출한 쪽으로 어떻게 넘기는지.
> - `unwrap`과 `expect`를 써도 되는 때가 언제인지.

## 두 가지 실패

Rust는 실패를 두 종류로 나눕니다.

- **버그.** 프로그램이 있을 수 없는 상태에 빠진 경우입니다. 끝을 넘어선 인덱스, 있어야 하는데 없는
  값 같은 것입니다. 이럴 때는 크게 알리면서 멈추는 것이 맞습니다. Rust는 이것을
  **패닉**(panic)이라고 부릅니다.
- **예상할 수 있는 실패.** 파일이 없을 수도 있고, 입력이 숫자가 아닐 수도 있습니다. 이런 일은
  평범하게 일어나므로 프로그램이 어떻게 할지 직접 정해야 합니다. Rust는 이런 실패를 **`Result`**로
  돌려줍니다.

패닉은 이미 만나 보았습니다. 짧은 목록에 `v[99]` 표현식을 쓰는 경우입니다. `panic!("message")`
매크로로 직접 일으킬 수도 있고, 실패한 값에 `unwrap`을 호출해서 일으킬 수도 있습니다.

> **먼저 예측해 보세요.**
>
> `"forty"`는 숫자가 아닙니다. `parse`는 어떻게 동작하고, `unwrap`은 그 결과를 어떻게 처리할까요?

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "forty".parse().unwrap();
    println!("{n}");
}
```

**프로그램의 메시지**

``` text
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

패닉은 발생한 위치와 이유를 출력하고, 프로그램은 0이 아닌 종료 코드로 끝납니다. 버그라면 그래도
괜찮습니다. 하지만 사용자가 입력만으로 일으킬 수 있는 일이라면 괜찮지 않습니다. 그래서 다음 절이
중요합니다.

## Result: 값으로 나타낸 성공과 실패

`parse`는 짐작하지 않습니다. 표준 라이브러리의 열거형(`enum`)인 `Result`를 반환합니다.

``` text
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Ok(value)`는 성공한 값을 담고, 그 타입은 `T`입니다. `Err(error)`는 에러를 담고, 그 타입은
`E`입니다. [7](07-enums-and-match.md)장의 `Option`과 같은 발상인데, 실패에 이유가 붙어 있다는 점이
다릅니다. 둘 다 처리할 때는 `match`를 씁니다.

**src/main.rs**

``` rust
fn main() {
    for text in ["42", "forty", "-7"] {
        match text.parse::<i32>() {
            Ok(n) => println!("{text:>6} -> number {n}"),
            Err(e) => println!("{text:>6} -> not a number ({e})"),
        }
    }
}
```

**출력**

``` text
    42 -> number 42
 forty -> not a number (invalid digit found in string)
    -7 -> number -7
```

`parse::<i32>()` 호출은 `parse`에게 어떤 타입을 만들어야 하는지 알려 줍니다. 이 작은 `::<i32>`
기호를 **터보피시**(turbofish)라고 부르는데, Rust가 타입을 스스로 알아낼 수 없을 때 씁니다.

## 내 함수에서 Result 반환하기

내가 만든 함수가 실패할 수 있다면 `Result`를 반환합니다. 여기서는 에러를 평범한 `String`으로 했는데,
첫 프로그램에는 이것으로 충분합니다.

**src/main.rs**

``` rust
fn parse_age(text: &str) -> Result<u32, String> {
    let age: u32 = match text.trim().parse() {
        Ok(n) => n,
        Err(_) => return Err(format!("'{text}' is not a number")),
    };
    if age > 150 {
        return Err(format!("{age} is too old to be true"));
    }
    Ok(age)
}

fn main() {
    for input in ["36", " 12 ", "abc", "200"] {
        match parse_age(input) {
            Ok(age) => println!("age {age}"),
            Err(msg) => println!("problem: {msg}"),
        }
    }
}
```

**출력**

``` text
age 36
age 12
problem: 'abc' is not a number
problem: 200 is too old to be true
```

`Result<u32, String>` 시그니처는 호출하는 모든 쪽에 하는 약속입니다. *나이를 받거나, 받지 못한
이유를 설명하는 메시지를 받습니다.* 호출한 쪽은 `Err` 경우를 먼저 처리하지 않고서는 나이를 쓸 수
없습니다.

## ? 연산자

한 함수가 실패할 수 있는 일을 여러 번 호출하면, 하나하나 `match`로 처리하는 코드가 어수선해집니다.
`?` 연산자는 흔한 처리를 대신 해 줍니다. 값이 `Ok`이면 안의 값을 꺼내서 계속 진행합니다. `Err`이면
**그 에러를 현재 함수에서 바로 반환합니다**(그림 14).

<figure>
<img src="figures/result.svg"
alt="그림 14. 실패할 수 있는 세 단계. 각 ?에서 프로그램은 Ok 길에 머무르거나 Err 길로 빠져나가고, 나머지 단계는 건너뜁니다." />
<figcaption aria-hidden="true"><strong>그림 14.</strong> 실패할 수 있는 세 단계. 각 ?에서 프로그램은
Ok 길에 머무르거나 Err 길로 빠져나가고, 나머지 단계는 건너뜁니다.</figcaption>
</figure>

**src/main.rs**

``` rust
use std::num::ParseIntError;

fn sum_numbers(text: &str) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for part in text.split(',') {
        let n: i32 = part.trim().parse()?;
        total += n;
    }
    Ok(total)
}

fn main() {
    println!("{:?}", sum_numbers("1, 2, 3"));
    println!("{:?}", sum_numbers("1, x, 3"));
}
```

**출력**

``` text
Ok(6)
Err(ParseIntError { kind: InvalidDigit })
```

`part.trim().parse()?` 줄이 핵심입니다. 숫자가 잘못되면 `sum_numbers`는 그 순간 멈추고 에러를 호출한
쪽에 넘깁니다. `match`는 없고, 에러를 무시할 수도 없습니다. `?` 연산자는 “아니면 에러를 반환한다”의
줄임말입니다. 또 에러를 함수의 에러 타입으로 변환해 주는데, `Box<dyn Error>`가 표준 에러를 무엇이든
받을 수 있는 것도 이 때문입니다.

`?` 연산자는 그 자신이 `Result`나 `Option`을 반환하는 함수 안에서만 쓸 수 있습니다. `main`은
기본적으로 아무것도 반환하지 않으므로 다음 코드는 실패합니다.

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "42".parse()?;
    println!("{n}");
}
```

**컴파일러의 메시지**

``` text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:30
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = "42".parse()?;
  |                              ^ cannot use the `?` operator in a function that returns `()`
```

컴파일러의 전체 메시지에는 고치는 방법도 나옵니다. `main`이 `Result`를 반환하게 바꾸라는 것입니다.
초보자에게 흔한 타입은 `Result<(), Box<dyn Error>>`입니다. “성공하면 아무것도 없고, 실패하면 *어떤
종류의 에러든* 하나”라고 읽으면 됩니다. `Box<dyn Error>`는 어떤 에러 타입이든 담을 수 있는
상자이므로 `?` 연산자가 모든 에러와 함께 동작합니다.

**src/main.rs**

``` rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "forty".parse()?;
    println!("{n}");
    Ok(())
}
```

**프로그램의 메시지**

``` text
Error: ParseIntError { kind: InvalidDigit }
```

`main`이 `Err`를 반환하면 프로그램은 그 에러를 출력하고 실패 코드로 종료합니다. 모든 것이 잘 되면
`main`은 `Ok(())` 값으로 끝납니다. `()` 값은 “반환할 것이 없다”는 뜻이고, `Ok`가 그것을 감쌉니다. 이
패턴은 [13](13-project-wordfreq.md)장 프로젝트의 바탕이 됩니다.

## Option을 Result로 바꾸기

`Option`이 있는데 이유가 담긴 에러가 필요할 때가 있습니다. `ok_or` 메서드가 그 일을 합니다.

**src/main.rs**

``` rust
fn first_word(text: &str) -> Result<&str, String> {
    text.split_whitespace()
        .next()
        .ok_or(String::from("the text is empty"))
}

fn main() {
    println!("{:?}", first_word("hello there"));
    println!("{:?}", first_word("   "));
}
```

**출력**

``` text
Ok("hello")
Err("the text is empty")
```

## 입력 읽기

실제 프로그램은 사용자에게서 텍스트를 받습니다. 다음 프로그램은 한 줄을 읽어서 숫자로 바꿔 보려고
합니다. 사용자의 입력을 기다리기 때문에 이 책 안에서는 실행할 수 없지만, `cargo run` 명령으로 직접
실행해 볼 수 있습니다.

**src/main.rs**

``` rust
use std::io;

fn main() {
    println!("Type a number:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("could not read the line");

    match input.trim().parse::<i32>() {
        Ok(n) => println!("double is {}", n * 2),
        Err(_) => println!("that was not a number"),
    }
}
```

`read_line`도 `Result`를 반환합니다. 읽기는 실패할 수 있기 때문입니다. 여기서는 `expect`를 썼는데,
실패하면 우리가 적은 메시지와 함께 프로그램이 비정상 종료됩니다. 아주 작은 프로그램이라면
괜찮습니다. 사람들이 의존하는 도구라면 `?` 연산자를 쓸 것입니다. `read_line(&mut input)` 줄은 우리의
`String`을 `&mut` 참조자로 빌려 주고, `read_line`은 입력된 텍스트를 거기에
덧붙입니다([5](05-borrowing.md)장에서 본 내용입니다).

## unwrap을 써도 되는 때

`unwrap()` 메서드와 `expect("why this cannot fail")` 메서드는 에러를 패닉으로 바꿉니다. 다음 경우에
쓰세요.

- 비정상 종료되어도 상관없는 **예제와 간단한 실험**
- 패닉이 곧 테스트가 실패하는 방식인 **테스트**
- 방금 직접 쓴 리터럴을 파싱하는 `"42".parse::<i32>().unwrap()`처럼, **실패가 불가능하다고 알고 있는
  경우**

`expect`를 쓴다면 그 호출이 성공해야 하는 *이유*를 적으세요. 실패했을 때 작성자가 무엇을 믿었는지 알
수 있습니다.

``` text
the list should not be empty
```

사용자, 파일, 네트워크가 잘못될 수 있는 일에는 쓰지 마세요. 그런 일에는 `Result`를 반환하고 `?`
연산자를 쓰세요.

> **다른 언어에서 오신 분께.**
>
> - **JavaScript, Python, Java, C#:** 예외는 호출 스택(call stack)을 타고 위로 날아가고, Python,
>   JavaScript, C#에서는 함수 시그니처가 이를 알려 주지 않습니다. (Java의 검사 예외는 알려 주지만,
>   일부뿐입니다.) Rust에서는 실패할 수 있다는 사실이 반환 타입에 들어 있고, `?` 연산자는 그것을
>   위로 넘기는, 눈에 보이는 한 글자짜리 방법입니다.
> - **Go:** `Result`와 `?` 연산자는 `val, err := ...; if err != nil { return err }` 코드와 같은
>   발상이고, 그 검사가 타입에 들어 있을 뿐입니다.
> - **C:** 아무도 확인하지 않는 `-1` 반환 코드는 이제 없습니다. 무시된 `Result`는 컴파일러 경고를
>   냅니다.

## 줄을 올바른 순서로

> **줄을 올바른 순서로.**
>
> 이 함수는 텍스트에서 숫자를 읽어 두 배로 만들거나, 파싱 에러를 반환합니다. 줄을 올바른 순서로 놓아
> 보세요.
>
> ``` text
>     Ok(n * 2)
> }
> use std::num::ParseIntError;
>     let n: i32 = text.parse()?;
> fn double(text: &str) -> Result<i32, ParseIntError> {
> fn main() {
> }
>     println!("{:?}", double("21"));
> ```

## 직접 해 보기

> **직접 해 보기.**
>
> 1.  `parse_age`에 두 번째 규칙을 추가해 보세요. 1보다 작은 나이도 에러입니다.
> 2.  `sum_numbers`에 `i32`에 담기에는 너무 큰 숫자, 예를 들어 `99999999999` 값을 넣고 에러를 읽어
>     보세요. `InvalidDigit`과 같은 종류입니까?
> 3.  `sum_numbers`에서 `?` 연산자를 `.unwrap()` 호출로 바꾸고 `"1, x"`로 호출해 보세요. 무엇이
>     달라집니까?
> 4.  `main`이 `Result<(), Box<dyn Error>>` 타입을 반환하게 하고, 호출 중 하나에 `?` 연산자를 써
>     보세요.

## 만들어 보기

> **만들어 보기.**
>
> `b`가 0일 때 에러를 반환하는 `fn divide(a: f64, b: f64) -> Result<f64, String>`을 작성해 보세요.
> 몇 쌍의 값으로 호출하고, 각각의 답이나 메시지를 출력합니다.
>
> 그다음 빈 슬라이스에는 에러를, 그 밖에는 평균을 반환하는
> `fn average(numbers: &[f64]) -> Result<f64, String>`을 작성해 보세요. 힌트:
> `numbers.iter().sum::<f64>()`.

## 스스로 확인

> **스스로 확인.**
>
> 1.  패닉과 `Result`는 어떻게 다릅니까? 각각 예를 하나씩 들어 보세요.
> 2.  `Result<T, E>`의 두 열거자는 무엇입니까?
> 3.  `?` 연산자는 `Err`에서 무엇을 합니까? `Ok`에서는 무엇을 합니까?
> 4.  아무것도 반환하지 않는 `main` 안에서 `?` 연산자가 컴파일되지 않는 이유는 무엇입니까?
> 5.  `unwrap`을 써도 되는 곳과 쓰면 안 되는 곳을 하나씩 말해 보세요.
> 6.  *[7](07-enums-and-match.md)장에서:* `Option`과 `Result`는 어떻게 다릅니까?
> 7.  *[8](08-collections.md)장에서:* `v.get(99)` 호출은 짧은 목록에서 무엇을 반환합니까?
>
> [정답은 책 끝에 있습니다.](answers.md#answers-09-errors)

> **정리.**
>
> - 패닉은 버그를 위한 것입니다. `Result<T, E>`는 예상할 수 있는 실패를 위한 것입니다.
> - `match`는 `Ok`와 `Err`를 처리합니다. `?` 연산자는 `Err`를 호출한 쪽에 넘기고 `Ok`는 풀어 줍니다.
> - `?` 연산자를 쓰는 함수는 그 자신도 `Result`를 반환해야 합니다. `main`에는
>   `Result<(), Box<dyn Error>>` 타입을 쓰세요.
> - `unwrap`과 `expect`는 둘 다 패닉을 일으킵니다. 테스트, 실험, 불가능한 경우에만 쓰세요.
