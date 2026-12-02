<!-- i18n: source=71eff349 status=draft -->

# 함수와 제어 흐름

<div class="lede">

이제 값을 저장할 수 있습니다. 이 장은 그 값으로 일을 하는 방법을 다룹니다. 단계를 함수로 묶고,
`if`로 선택하고, 반복문으로 일을 되풀이합니다. 또한 대부분의 초보자를 놀라게 하는 개념 하나를
배웁니다. Rust에서는 거의 모든 것이 표현식입니다.

</div>

> **배울 내용.**
>
> - 매개변수와 반환값이 있는 함수를 작성하는 방법.
> - 구문과 표현식의 차이.
> - `if`, `loop`, `while`, `for`.
> - 엉뚱한 세미콜론 하나가 함수를 망가뜨릴 수 있는 이유.

## 함수

함수는 이미 하나 작성해 보았습니다. `main`입니다. 이번에는 두 번째 함수입니다.

**src/main.rs**

``` rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let total = add(2, 3);
    println!("2 + 3 = {total}");
}
```

**출력**

``` text
2 + 3 = 5
```

첫 줄을 부분별로 읽어 보겠습니다.

- `fn add` 부분은 “이름이 `add`인 함수”라는 뜻입니다.
- `(a: i32, b: i32)` 부분은 *매개변수*(parameter)를 나열합니다. 각 매개변수에는 이름과 타입이
  있습니다. 여기서는 Rust가 항상 타입을 쓰라고 요구합니다.
- `-> i32` 부분은 함수가 `i32`를 *반환한다*(return)는 뜻입니다.
- 본문은 `a + b`입니다. `return`도 없고 세미콜론도 없습니다. 일부러 그렇게 했으며, 이유는 다음
  절에서 설명합니다.

아무것도 반환하지 않는 함수에는 `->`가 없습니다. `main`에서 이미 보았습니다.

## 구문과 표현식

Rust에는 두 종류의 줄이 있습니다.

- **구문**(statement)은 무언가를 하고 값을 돌려주지 않습니다. `let x = 5;` 줄이 구문입니다.
- **표현식**(expression)은 값을 계산해 냅니다. `a + b` 식이 표현식입니다. `5`도 표현식입니다.
  `add(2, 3)` 같은 호출도 그렇습니다.

블록 `{ ... }`도 표현식입니다. 블록의 값은 마지막 줄의 값이며, **그 줄에 세미콜론이 없을 때**
그렇습니다.

**src/main.rs**

``` rust
fn main() {
    let y = {
        let x = 3;
        x + 1
    };
    println!("y is {y}");
}
```

**출력**

``` text
y is 4
```

안쪽 블록이 `x`를 만들고, 마지막 줄 `x + 1`에는 세미콜론이 없으므로 블록의 값은 `4`입니다. 그 값이
`y`에 들어갑니다. 함수 본문도 블록이므로, 세미콜론이 없는 마지막 표현식이 함수가 반환하는 값입니다.
위에서 `a + b`가 동작한 이유가 이것입니다.

### 세미콜론의 함정

세미콜론을 붙이면 표현식이 구문으로 바뀌고, 구문에는 값이 없습니다.

> **먼저 예측해 보세요.**
>
> 이 버전의 `add_one`에는 `x + 1` 뒤에 세미콜론이 있습니다. 컴파일될까요? 컴파일러는 무엇이라고 말할
> 것 같습니까?

**src/main.rs**

``` rust
fn add_one(x: i32) -> i32 {
    x + 1;
}

fn main() {
    println!("{}", add_one(1));
}
```

**컴파일러의 메시지**

``` text
error[E0308]: mismatched types
 --> src/main.rs:1:23
  |
1 | fn add_one(x: i32) -> i32 {
  |    -------            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     x + 1;
  |          - help: remove this semicolon to return this value
```

함수는 `i32`를 약속했지만 `()` 값을 반환했습니다. 빈 괄호 `()`는 Rust에서 “아무것도 없음”을 뜻하는
이름입니다. 컴파일러가 세미콜론을 가리키며 지우라고 알려 줍니다. 초보자가 가장 흔히 겪는 에러 가운데
하나이며, 이제 보면 바로 알아볼 수 있습니다.

`return`으로 함수를 일찍 끝낼 수도 있습니다. 중간에 멈추고 싶을 때 사용하세요.

**src/main.rs**

``` rust
fn sign(n: i32) -> &'static str {
    if n < 0 {
        return "negative";
    }
    if n == 0 {
        return "zero";
    }
    "positive"
}

fn main() {
    println!("{}", sign(-4));
    println!("{}", sign(0));
    println!("{}", sign(9));
}
```

**출력**

``` text
negative
zero
positive
```

`&'static str` 타입은 지금은 무시하세요. 코드에서 따옴표 사이에 쓴 텍스트의 타입입니다. 다음 두 개의
장에서 제대로 만나게 됩니다.

## if로 선택하기

**src/main.rs**

``` rust
fn main() {
    let temperature = 18;

    if temperature > 25 {
        println!("hot");
    } else if temperature > 15 {
        println!("mild");
    } else {
        println!("cold");
    }
}
```

**출력**

``` text
mild
```

다른 많은 언어와 다른 규칙이 두 가지 있습니다.

1.  조건을 괄호로 감쌀 필요가 없습니다.
2.  조건은 `bool` 타입이어야 합니다. Rust는 숫자를 참이나 거짓으로 취급하지 않습니다.

**src/main.rs**

``` rust
fn main() {
    let n = 3;
    if n {
        println!("yes");
    }
}
```

**컴파일러의 메시지**

``` text
error[E0308]: mismatched types
 --> src/main.rs:3:8
  |
3 |     if n {
  |        ^ expected `bool`, found integer
```

`if`는 표현식이므로 값을 줄 수 있습니다. 각 분기는 같은 타입이어야 합니다.

**src/main.rs**

``` rust
fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {kind}");
}
```

**출력**

``` text
7 is odd
```

`%` 기호는 나눗셈의 나머지를 줍니다. 값을 주는 `if`는 다른 언어의 삼항 연산자(`? :`)가 하는 일을
합니다. 평범한 `if`일 뿐입니다.

## 일 되풀이하기

Rust에는 세 가지 반복문이 있습니다.

**`loop`**는 `break`를 만날 때까지 영원히 반복합니다. `break`에 값을 줄 수 있으며, 그러면 이
반복문도 표현식이 됩니다.

**src/main.rs**

``` rust
fn main() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 4 {
            break count * 10;
        }
    };
    println!("result is {result}");
}
```

**출력**

``` text
result is 40
```

`count += 1` 식은 `count = count + 1`의 줄임 표현입니다.

**`while`**은 조건이 참인 동안 반복합니다.

**src/main.rs**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}...");
        n -= 1;
    }
    println!("liftoff");
}
```

**출력**

``` text
3...
2...
1...
liftoff
```

**`for`**는 어떤 것의 항목을 하나씩 거쳐 갑니다. 가장 자주 쓰게 될 반복문입니다.

**src/main.rs**

``` rust
fn main() {
    for i in 1..4 {
        println!("i = {i}");
    }

    let names = ["Ada", "Grace", "Linus"];
    for name in names {
        println!("hello, {name}");
    }

    for i in (1..=3).rev() {
        println!("down: {i}");
    }
}
```

**출력**

``` text
i = 1
i = 2
i = 3
hello, Ada
hello, Grace
hello, Linus
down: 3
down: 2
down: 1
```

`1..4` 표현은 *범위*(range)입니다. 1에서 시작해서 4 **앞에서** 멈춥니다. `1..=3` 표현은 마지막
숫자를 포함합니다. `.rev()` 메서드는 거꾸로 갑니다. `for name in names`처럼 항목 자체를 돌 때는 틀릴
만한 인덱스가 없습니다.

`continue`는 이번 차례의 나머지를 건너뛰고 다음 차례로 갑니다. `break`는 반복문을 빠져나갑니다.

## 모아서 써 보기

이 프로그램은 숫자를 출력하되, 3이나 5로 나누어떨어지는 숫자는 단어로 출력합니다. 함수, 반복문, `if`
체인을 사용합니다.

**src/main.rs**

``` rust
fn label(n: u32) -> String {
    if n % 15 == 0 {
        String::from("fizzbuzz")
    } else if n % 3 == 0 {
        String::from("fizz")
    } else if n % 5 == 0 {
        String::from("buzz")
    } else {
        n.to_string()
    }
}

fn main() {
    for n in 1..=15 {
        println!("{}", label(n));
    }
}
```

**출력**

``` text
1
2
fizz
4
buzz
fizz
7
8
fizz
buzz
11
fizz
13
14
fizzbuzz
```

이 함수는 `String`을 반환합니다. `String`은 실행할 때 만들 수 있는, 내가 소유하는 텍스트 조각입니다.
(`String::from("fizz")` 호출은 따옴표로 쓴 리터럴로 `String`을 하나 만듭니다.) 텍스트가 왜 두
종류인지는 [4](04-ownership.md)장에서 설명합니다. 지금은 `if`의 모든 분기가 `String`을 반환하고,
어느 것도 세미콜론으로 끝나지 않는다는 점만 눈여겨보세요.

## 주석

`//` 뒤의 모든 것은 컴파일러가 무시합니다. 주석에는 무엇을 하는지가 아니라 **왜** 그런지를 쓰세요.

**src/main.rs**

``` rust
fn main() {
    // This line is a comment.
    let seconds = 90; // and so is this part
    println!("{seconds}");
}
```

**출력**

``` text
90
```

## 줄을 올바른 순서로

> **줄을 올바른 순서로.**
>
> 이 줄들은 `3`, `2`, `1`, 그리고 `go!`를 출력하는 프로그램이 됩니다. 올바른 순서로 놓아 보세요.
>
> ``` text
>         n -= 1;
>     println!("go!");
>     while n > 0 {
> fn main() {
>     }
>         println!("{n}");
> }
>     let mut n = 3;
> ```

## 직접 해 보기

> **직접 해 보기.**
>
> 1.  fizzbuzz 프로그램에서 반복 범위를 `1..=30`으로 바꾸세요.
> 2.  7로 나누어떨어지는 숫자에는 `label` 함수가 `"bang"`도 반환하게 만드세요.
> 3.  `label`의 마지막 표현식 뒤에 세미콜론을 붙이고 에러를 읽어 보세요.
> 4.  2부터 10까지의 짝수를 출력하는 `for` 반복문을 작성하세요. `.step_by(2)` 메서드를 사용하세요:
>     `for i in (2..=10).step_by(2)`.

## 만들어 보기

> **만들어 보기.**
>
> `fn is_leap(year: u32) -> bool` 함수를 작성하세요. 4로 나누어떨어지는 해는 윤년입니다. 단, 100으로
> 나누어떨어지는 해는 윤년이 아니며, 400으로도 나누어떨어지면 다시 윤년입니다. 그런 다음 1896년부터
> 1912년까지 각 해가 윤년인지 출력하세요.
>
> 힌트: `&&`(그리고), `||`(또는), `!`(부정) 연산자로 조건을 결합할 수 있습니다.

## 스스로 확인

> **스스로 확인.**
>
> 1.  반환 타입이 `-> i32`인 함수가 세미콜론이 붙은 `a * b;` 구문으로 끝납니다. 컴파일러는
>     무엇이라고 말하며, 어떻게 고칩니까?
> 2.  이 블록의 값은 무엇입니까? `{ let a = 2; a + 1 }`
> 3.  `for i in 1..5` 반복문은 5를 포함합니까?
> 4.  Rust는 `if 1 { ... }` 코드를 왜 거부합니까?
> 5.  *[2](02-values-and-variables.md)장에서:* `let x = 5;` 구문 다음에 `let x = "five";` 구문이
>     오면 무슨 일이 일어나며, 왜 동작합니까?
> 6.  *[2](02-values-and-variables.md)장에서:* 바꿀 수 있는 변수는 어떻게 만듭니까?
>
> [정답은 책 끝에 있습니다.](answers.md#answers-03-functions-and-control-flow)

> **정리.**
>
> - 함수는 타입이 있는 매개변수와 `->` 반환 타입을 나열합니다. 세미콜론이 없는 마지막 표현식이
>   함수의 값입니다.
> - 세미콜론은 표현식을 값이 없는 구문으로 바꿉니다.
> - `if` 조건은 `bool` 타입이어야 하며, `if` 자체가 값을 줄 수 있습니다.
> - `loop`, `while`, `for`는 일을 되풀이합니다. 보통은 범위를 도는 `for`를 선택합니다.
