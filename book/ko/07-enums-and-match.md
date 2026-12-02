<!-- i18n: source=5a18260a status=draft -->

# 열거형, Option, match

<div class="lede">

구조체는 “값이 *이것과 이것과 이것*을 가진다”라고 말합니다. *열거형*(enum)은 “값이 *이것이거나
저것이거나 그것*이다”라고 말합니다. 열거형은 `match`와 함께 쓰면, 다른 언어가 `null`과 플래그와
주석에 맡겨 두는 일을 Rust가 해내는 방법이 됩니다.

</div>

> **배울 내용.**
>
> - 안에 데이터가 있는 열거형과 없는 열거형을 정의하는 방법.
> - `match`가 어떻게 동작을 고르는지, 그리고 왜 모든 경우를 다뤄야 하는지.
> - `Option`이 무엇이며 Rust가 `null`을 어떻게 피하는지.
> - `if let`이 하나의 경우를 어떻게 처리하는지.

## 종류 중에서 고르기

어떤 값은 몇 가지 뚜렷한 종류 중 하나입니다. 신호등은 빨강, 노랑, 초록 중 하나입니다. 동전은 페니,
니켈, 다임, 쿼터 중 하나입니다. **열거형**은 이런 종류를 나열합니다(`enum`은 *enumeration*, 즉
열거의 줄임말입니다). 각 종류를 **열거자**(variant)라고 부릅니다.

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

**출력**

``` text
stop
slow down
go
```

열거자는 열거형의 이름과 `::` 기호로 씁니다. 예를 들면 `Light::Red`입니다. `Light` 타입의 값은
정확히 셋 중 하나이며, 둘이 동시에 되는 일도, 다른 무엇이 되는 일도 없습니다.

## match

`match`는 값을 **패턴**(pattern)의 목록과 위에서 아래로 비교합니다. 맞는 첫 번째 패턴의 코드가
실행됩니다(그림 11). 각 줄을 *갈래*(arm)라고 부릅니다. 갈래는 패턴, `=>`, 표현식으로 이루어집니다.
`match`도 표현식이므로 값을 줍니다.

<figure>
<img src="figures/match.svg"
alt="그림 11. match가 고르는 방법. 값을 각 패턴과 위에서 아래로 차례로 검사하고, 맞는 첫 번째 패턴이 선택됩니다. 빠진 경우가 있으면 코드가 빌드되지 않습니다." />
<figcaption aria-hidden="true"><strong>그림 11.</strong> match가 고르는 방법. 값을 각 패턴과 위에서
아래로 차례로 검사하고, 맞는 첫 번째 패턴이 선택됩니다. 빠진 경우가 있으면 코드가 빌드되지
않습니다.</figcaption>
</figure>

### 모든 경우를 다뤄야 하는 match

> **먼저 예측해 보세요.**
>
> 이 `match`에는 `Dime`에 대한 갈래가 없습니다. 컴파일러는 어떻게 할까요?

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

**컴파일러의 메시지**

``` text
error[E0004]: non-exhaustive patterns: `Coin::Dime` not covered
  --> src/main.rs:8:11
   |
 8 |     match c {
   |           ^ pattern `Coin::Dime` not covered
```

프로그램은 거부됩니다. `match`는 **철저해야**(exhaustive) 합니다. 가능한 모든 값에 갈래가 있어야
합니다. 이것은 선물입니다. 나중에 열거형에 새 열거자를 추가하면, 컴파일러는 이제 빈틈이 생긴
프로그램 안의 모든 `match`를 보여 줍니다(`_` 갈래로 끝나는 `match`는 예외입니다. 그 갈래가 문제를
가립니다). 하나도 빠뜨릴 수 없습니다.

“그 밖의 모든 것”을 뜻하려면 `_` 패턴을 씁니다:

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

**출력**

``` text
0: zero
1: small
7: medium
15: big and odd
42: big and even
```

여기에는 새로운 패턴이 여러 개 나옵니다. `1 | 2 | 3` 패턴은 “1 또는 2 또는 3”을 뜻하고, `4..=10`
패턴은 범위이며, `x if x % 2 == 0` 패턴은 값을 `x`에 바인딩하고 조건(*매치 가드*, guard)을 더합니다.
`_` 패턴은 무엇이든 받아들입니다.

## 데이터를 담는 열거자

진짜 힘은 열거자가 값을 담을 수 있다는 데 있습니다. 열거자마다 서로 다른 것을 담을 수 있습니다.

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

**출력**

``` text
saying: hello
moving by 3,-1
bye
```

`Command::Say(text)` 갈래에서는 패턴이 데이터를 *분해해서* 이름을 붙입니다. 값이 정말 `Say`일 때만
그 텍스트에 접근할 수 있습니다. 많은 언어에서는 클래스 계층을 쓰거나, “종류” 필드와 일부 종류에서만
의미가 있는 필드를 함께 가진 구조체를 씁니다. 여기서는 컴파일러가 엉뚱한 것을 읽는 일이 없도록
보장합니다.

열거형도 구조체처럼 `impl` 블록 안에 메서드를 가질 수 있습니다.

## Option: null의 끝

많은 언어에는 `null`, `None`, `nil` 같은 특별한 값이 있어서, 어떤 변수든 몰래 그 값을 가지고 있을 수
있습니다. 이 값을 실수로 쓰는 것은 프로그램이 비정상 종료되는 유명한 원인입니다. Rust에는 `null`이
없습니다. 대신 표준 라이브러리가 “값이 있을 수도 있고 없을 수도 있다”는 개념을 위한 열거형을
정의합니다:

``` text
enum Option<T> {
    None,
    Some(T),
}
```

`T`는 아무 타입이나 나타냅니다. `Option<i32>` 값은 숫자를 담은 상자인 `Some(5)`이거나, 빈 상자인
`None`입니다(그림 12). 앞에 `Option::` 부분을 쓸 필요는 없습니다. `Some`과 `None`은 어디서나 쓸 수
있습니다.

<figure>
<img src="figures/option.svg"
alt="그림 12. Option은 비어 있을 수도 있는 상자입니다. Rust는 안을 보기 전에 두 경우를 모두 처리하게 합니다." />
<figcaption aria-hidden="true"><strong>그림 12.</strong> Option은 비어 있을 수도 있는 상자입니다.
Rust는 안을 보기 전에 두 경우를 모두 처리하게 합니다.</figcaption>
</figure>

답을 찾지 못할 수도 있는 함수는 `Option`을 반환합니다:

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

**출력**

``` text
found 4
no even number
```

호출하는 쪽은 `None`을 **반드시** 처리해야 합니다. `match`가 철저하기 때문입니다. 또한 `Option<i32>`
값을 마치 `i32`인 것처럼 쓸 수도 없습니다:

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: Option<i32> = Some(3);
    let c = a + b;
    println!("{c}");
}
```

**컴파일러의 메시지**

``` text
error[E0277]: cannot add `Option<i32>` to `i32`
 --> src/main.rs:4:15
  |
4 |     let c = a + b;
  |               ^ no implementation for `i32 + Option<i32>`
```

이것이 요령의 전부입니다. “없을 수도 있다”는 경우가 타입의 일부이므로, 값을 쓰기 전에 반드시 그
경우를 다뤄야 합니다. Rust에서 `String`은 절대 null일 수 없습니다. 무언가가 없을 수 있다면 그 타입이
`Option<String>`입니다. 컴파일러는 그 약속을 지키게 합니다.

> **다른 언어에서 오신 분께.**
>
> - **JavaScript, Python, Java, C#:** 이런 언어에서는 어떤 객체 변수든 `null`이나 `None`일 수 있고,
>   프로그램이 비정상 종료되고 나서야 알게 됩니다. Rust에서는 `Option`만 비어 있을 수 있으며,
>   컴파일러가 모든 사용을 검사합니다.
> - **C와 C++:** `Option<&T>` 타입은 유효하거나 null인 포인터라고 생각하면 됩니다. 컴파일러가 null
>   검사를 강제합니다.

## Option을 위한 단축 방법

모든 `Option`마다 완전한 `match`를 쓰면 길어집니다. 세 가지 단축 방법으로 대부분의 경우를 해결할 수
있습니다.

**`if let`**은 하나의 패턴에 대해서만 코드를 실행하고 나머지는 무시합니다:

**src/main.rs**

``` rust
fn main() {
    let maybe_name: Option<&str> = Some("Ada");

    if let Some(name) = maybe_name {
        println!("hello, {name}");
    }
}
```

**출력**

``` text
hello, Ada
```

**`unwrap_or`** 메서드는 상자가 비어 있으면 기본값을 줍니다:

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

**출력**

``` text
best = 90
best = 0
```

**`unwrap`과 `expect`**는 값을 꺼내고, 상자가 비어 있으면 **프로그램을 비정상 종료시킵니다**. 빠른
실험이나 값이 있다고 확신할 때는 괜찮습니다. 바깥세상에서 들어오는 값에는 쓰지 마세요. 대신 무엇을
써야 하는지는 [9](09-errors.md)장에서 보여 줍니다.

## 줄을 올바른 순서로

> **줄을 올바른 순서로.**
>
> 이 프로그램은 `Red`에는 `stop`을, 그 밖의 모든 값에는 `go`를 출력합니다. 줄을 올바른 순서로 놓아
> 보세요.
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

## 직접 해 보기

> **직접 해 보기.**
>
> 1.  첫 번째 예제에 `Light::Flashing` 열거자를 추가하고 에러를 읽어 보세요. 어느 줄을 가리킵니까?
> 2.  `Command` 예제에 `Shout(String)` 열거자를 추가하고, 컴파일러가 몇 곳을 고치게 만드는지 확인해
>     보세요.
> 3.  `if let Some(n) = first_even(&[2, 4])` 코드를 써서 `n`을 출력해 보세요.
> 4.  `first_even(&[1, 3])` 호출에 `.unwrap()` 메서드를 붙여 보고 패닉 메시지를 읽어 보세요.

## 만들어 보기

> **만들어 보기.**
>
> 열거자가 `Circle(f64)`(반지름), `Rect { w: f64, h: f64 }`, `Square(f64)`인 열거형 `Shape`를
> 작성하세요. `match`를 사용하는 `area(&self) -> f64` 메서드를 추가하세요. 원에는
> `std::f64::consts::PI * r * r` 식을 사용하세요.
>
> 그다음 가장 큰 넓이를 반환하고, 목록이 비어 있으면 `None`을 반환하는
> `fn largest_area(shapes: &[Shape]) -> Option<f64>` 함수를 작성하세요.

## 스스로 확인

> **스스로 확인.**
>
> 1.  `match`가 *철저하다*(exhaustive)는 것은 무슨 뜻입니까? 그것이 왜 유용합니까?
> 2.  `Some(5)`와 `None`의 차이는 무엇입니까?
> 3.  `Option<i32>` 값을 `i32` 값에 더할 수 없는 이유는 무엇입니까?
> 4.  `match` 대신 `if let`을 고르는 때는 언제입니까?
> 5.  패턴에서 `_`는 무슨 뜻입니까?
> 6.  *[6](06-structs-and-methods.md)장에서:* `&self` 형태와 `&mut self` 형태의 차이는 무엇입니까?
> 7.  *[5](05-borrowing.md)장에서:* 하나의 값에 대해 `&mut` 참조자를 동시에 몇 개까지 살려 둘 수
>     있습니까?
>
> [정답은 책 끝에 있습니다.](answers.md#answers-07-enums-and-match)

> **정리.**
>
> - 열거형은 여러 열거자 중 하나인 값이며, 열거자는 데이터를 담을 수 있습니다.
> - `match`는 값을 패턴과 비교하며, 모든 경우를 다뤄야 합니다.
> - `Option<T>` 타입은 `Some(value)`이거나 `None`입니다. Rust에는 `null`이 없습니다.
> - `if let`은 한 경우를 처리하고, `unwrap_or` 메서드는 기본값을 주며, `unwrap` 메서드는 `None`을
>   만나면 프로그램을 비정상 종료시킵니다.
