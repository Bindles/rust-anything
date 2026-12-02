<!-- i18n: source=35654892 status=draft -->

# 트레잇과 제네릭, 가볍게

<div class="lede">

지금까지 모든 함수는 구체적인 타입 하나만 다루었습니다. 하지만 같은 코드가 여러 타입에서 동작하면
좋을 때가 많습니다. 비교할 수 있는 것들로 이루어진 어떤 목록에서든 가장 큰 값을 찾거나, 자기 이름을
말할 수 있는 것이면 무엇이든 출력하는 식입니다. Rust는 제네릭(generic)과 트레잇(trait)으로 이것을
합니다. 이 장에서는 가볍게 첫걸음만 뗍니다.

</div>

> **배울 내용.**
>
> - 제네릭 함수가 무엇이고, `T`가 무엇을 뜻하는지.
> - 트레잇이 무엇이고, 내가 만든 타입에 어떻게 구현하는지.
> - 트레잇 바운드(trait bound)로 “이런 일을 할 수 있는 모든 타입”을 어떻게 말하는지.
> - 늘 쓰게 될 트레잇: `Debug`, `Display`, `Clone`, `PartialEq`.
> - 컴파일러가 *라이프타임*(lifetime)을 말할 때 무슨 뜻인지, 그리고 지금은 어떻게 하면 되는지.

## 이미 제네릭을 써 보았습니다

돌아보세요. `Vec<i32>`, `Option<String>`, `HashMap<&str, u32>` 같은 타입이 있었습니다. 꺾쇠괄호 안의
부분이 *타입 매개변수*입니다. `Vec<T>`는 어떤 `T`에서든 동작하는 하나의 정의입니다. 이것을
**제네릭** 타입이라고 합니다.

제네릭 함수도 직접 쓸 수 있습니다. 먼저 목록에서 가장 큰 숫자를 찾는 함수를, `i32` 전용으로 써
봅니다.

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

**출력**

``` text
9
```

모든 타입에서 동작하게 하려면 `i32` 타입을 타입 매개변수 `T`로 바꿉니다.

> **먼저 예측해 보세요.**
>
> `i32` 타입을 `T`로 바꾸었을 뿐 다른 것은 그대로입니다. 컴파일될까요? 어떤 타입인지 모르는 두 값을
> 비교하는 데 무엇이 문제일 수 있을까요?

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

**컴파일러의 메시지**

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

`T`는 *어떤* 타입이든 될 수 있고, 모든 타입을 `>` 연산자로 비교할 수 있는 것은 아닙니다.
“무엇이든”을 뜻하는 타입은 무엇을 할 수 있어야 하는지 말해 주기 전에는 아무것도 할 수 없습니다.
컴파일러의 `help` 줄이 방법을 정확히 보여 줍니다. **`T`를 트레잇으로 제한하세요.**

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

**출력**

``` text
9
1.5
zebra
```

이제 함수 하나가 정수, 부동소수점 수, 텍스트에서 모두 동작합니다. `T: PartialOrd` 표기는 “순서를
비교할 수 있는 모든 타입 `T`”라고 읽습니다. 이 조건을 **트레잇 바운드**라고 합니다.

## 트레잇: 공유하는 동작

**트레잇**은 타입이 할 수 있는 일의 목록입니다. 일종의 약속입니다. *이 트레잇을 구현하는 타입은 이
메서드들을 가집니다.* Java, C#, TypeScript의 인터페이스를 안다면, 트레잇은 그것과 아주 비슷합니다.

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

**출력**

``` text
Woof!
Tom says meow
```

`trait Speak { ... }` 구문은 메서드의 시그니처를 나열합니다. `impl Speak for Dog { ... }` 구문은
“`Dog`가 그 약속을 지킨다”는 뜻이고, 메서드의 본문을 줍니다. 한 타입이 여러 트레잇을 구현할 수
있습니다.

이번에는 `Speak`를 구현하는 **모든** 타입을 받는 함수를 써 봅니다.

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

**출력**

``` text
Listen: Woof!
Listen: Beep.
Beep. Beep.
```

`&impl Speak` 표기와 `<T: Speak>` 표기는 같은 뜻입니다. 앞의 것이 더 짧고, 뒤의 것이 더 유연합니다.
Rust는 실제로 쓰는 타입마다 각각에 특화된 기계어 코드를 만들어 주므로 실행할 때 찾아보는 과정이
없고, 속도는 타입마다 손으로 쓴 함수와 같습니다. 대가는 빌드할 때 치릅니다. 컴파일할 코드가 늘어나고
프로그램이 커집니다. (Rust에는 실행할 때 정하는 방법도 있습니다. 그것은 나중에 다룹니다.)

트레잇에는 *기본* 메서드를 넣을 수 있습니다. 타입은 이것을 그대로 쓰거나 바꿔 쓸 수 있습니다.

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

**출력**

``` text
Hello, Ada!
```

## 날마다 쓰게 될 트레잇

표준 라이브러리에는 많은 트레잇이 정의되어 있습니다. 그중 몇 가지는 거의 모든 프로그램에 나옵니다.

| 트레잇       | 얻는 것                                  | 얻는 방법                          |
|--------------|------------------------------------------|------------------------------------|
| `Debug`      | `{:?}` 서식으로 출력                     | `#[derive(Debug)]`                 |
| `Clone`      | `.clone()`                               | `#[derive(Clone)]`                 |
| `Copy`       | 이동 대신 복사 (스택에만 있는 작은 타입) | `#[derive(Clone, Copy)]`           |
| `PartialEq`  | `==` 연산자와 `!=` 연산자                | `#[derive(PartialEq)]`             |
| `PartialOrd` | `<`, `>` 등                              | `#[derive(PartialEq, PartialOrd)]` |
| `Display`    | `{}` 서식으로 출력                       | 직접 작성                          |

`derive`는 컴파일러에게 구현을 대신 작성해 달라고 요청합니다. 다음은 트레잇을 여러 개 파생한
타입입니다.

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

**출력**

``` text
Point { x: 1, y: 2 } Point { x: 1, y: 2 }
equal? true
moved? no: Point is Copy, so a is still usable: 1
```

`Point`가 `Copy`이므로 `let b = a;` 구문은 이동하지 않고 복사합니다([4](04-ownership.md)장 참고).

`Display`는 파생할 수 없습니다. 내 타입이 어떻게 보여야 하는지는 나만 알기 때문입니다. `Display`가
없으면 `println!("{}", p)` 호출은 에러입니다.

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

**컴파일러의 메시지**

``` text
error[E0277]: `Point` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:20
  |
8 |     println!("{}", p);
  |               --   ^ `Point` cannot be formatted with the default formatter
```

그러니 직접 작성합니다.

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

**출력**

``` text
(1, 2)
(1, 2)
```

`fmt`의 모양은 언제나 같습니다. `write!` 매크로로 `f`에 씁니다. 덤으로, `Display`를 구현한 타입은
무엇이든 `.to_string()` 메서드를 공짜로 얻습니다.

> **다른 언어에서 오신 분께.**
>
> - **Java, C#, TypeScript:** 트레잇은 인터페이스와 비슷합니다. 다른 점은, 타입이 트레잇을 별도의
>   `impl` 블록으로 얻는다는 것과, 표준 라이브러리의 타입에도 내가 만든 트레잇을 구현할 수 있다는
>   것입니다.
> - **Python:** 트레잇은 프로토콜이나 추상 베이스 클래스와 비슷합니다. `Display`는 `__str__`,
>   `Debug`는 `__repr__`, `PartialEq`는 `__eq__`에 해당합니다.
> - **C++:** 제네릭은 템플릿과 비슷하지만, 트레잇 바운드는 함수를 쓸 때 한 번 검사하고 사용할 때마다
>   검사하지 않기 때문에 에러 메시지가 짧다는 차이가 있습니다. (C++20의 컨셉도 비슷한 일을 합니다.)
> - **Go:** 인터페이스와 비슷하지만, 타입이 어떤 트레잇을 구현하는지 명시적으로 말해야 합니다.

## 라이프타임 첫인상

곧 *라이프타임*에 관한 에러를 만나게 됩니다. 나중에 급할 때 만나는 것보다, 여기서 차분한 설명과 함께
보는 편이 낫습니다.

> **나중을 위해.**
>
> 라이프타임은 더 큰 주제이고, 이 책에는 이 페이지에서 다루는 것 이상은 필요하지 않습니다. 초보자일
> 때는 직접 쓸 일이 드뭅니다.

다음은 두 문자열 중 더 긴 것을 반환하는 함수입니다.

**src/main.rs**

``` rust
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**컴파일러의 메시지**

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

이 함수는 참조자를 반환합니다. 참조자는 충분히 오래 사는 것을 가리켜야
합니다([5](05-borrowing.md)장). 컴파일러는 알아야 합니다. 답이 `a`에서 빌린 것입니까, `b`에서 빌린
것입니까? 이것을 **라이프타임 이름**으로 알려 주며, `'a`처럼 씁니다. 뜻은 이렇습니다. “결과는 그
결과가 나온 입력들보다 오래 살지 않습니다.”

**src/main.rs**

``` rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**출력**

``` text
hello
```

라이프타임은 참조자가 유효한 기간이고, `'a` 표기는 그 이름일 뿐입니다. 시그니처에서 이것은 들어오는
참조자와 나가는 참조자를 이어 주는 표시입니다. 무엇이 얼마나 오래 사는지를 바꾸지는 않습니다. 둘이
어떤 관계인지만 컴파일러에게 알려 주어서, 컴파일러가 코드를 검사할 수 있게 합니다. 컴파일러가
라이프타임을 요구하면, 위처럼 컴파일러가 제안한 표시를 붙이세요. 입력 중 참조자가 정확히 하나뿐인
함수(또는 `&self` 참조자를 받는 메서드)에서는 컴파일러가 표시를 대신 채워 줍니다.
[5](05-borrowing.md)장의 `first_word(s: &str) -> &str` 함수가 표시 없이도 컴파일된 것은
그래서입니다.

## 줄을 올바른 순서로

> **줄을 올바른 순서로.**
>
> 이 프로그램은 `Area` 트레잇을 정의하고, `Square`에 구현하고, 넓이를 출력합니다. 줄을 올바른 순서로
> 놓아 보세요.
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

## 직접 해 보기

> **직접 해 보기.**
>
> 1.  `Speak`를 구현하는 세 번째 타입을 추가하고, 그 타입에 `announce`를 호출해 보세요.
> 2.  `Robot`에 `#[derive(Debug)]` 속성을 추가하고 `{:?}` 서식으로 출력해 보세요.
> 3.  `a == b` 비교가 거짓이 되도록 `Point`를 바꾸고, `PartialOrd` 트레잇을 파생해서 `a < b` 비교를
>     써 보세요.
> 4.  `longest`에서 `<'a>` 부분을 지우고 에러를 다시 읽어 보세요. 이제 `help:` 줄은 무엇이라고
>     합니까?

## 만들어 보기

> **만들어 보기.**
>
> 다음 두 메서드를 가진 `Shape` 트레잇을 작성해 보세요. `fn area(&self) -> f64`와
> `fn name(&self) -> String`입니다. 이것을 `Circle { radius: f64 }` 구조체와
> `Rect { w: f64, h: f64 }` 구조체에 구현합니다. 그다음 `circle: 78.5` 같은 텍스트를 반환하는 제네릭
> 함수 `describe`를 작성해 보세요. 시그니처는 `fn describe<T: Shape>(shape: &T) -> String`입니다.

## 스스로 확인

> **스스로 확인.**
>
> 1.  `fn largest<T: PartialOrd>`의 `T`는 무엇을 나타냅니까? `: PartialOrd` 부분은 무엇을 더합니까?
> 2.  트레잇이란 무엇입니까? 한 문장으로 말해 보세요.
> 3.  `Debug`와 `Display`는 어떻게 다릅니까? 둘 중 어느 것을 파생할 수 있습니까?
> 4.  `#[derive(Clone, Copy)]` 속성은 구조체를 어떻게 바꿉니까?
> 5.  `'a` 같은 라이프타임은 컴파일러에게 무엇을 알려 줍니까?
> 6.  *[7](07-enums-and-match.md)장에서:* `Option<T>`란 무엇입니까?
> 7.  *[4](04-ownership.md)장에서:* 이동과 복사는 어떻게 다릅니까?
>
> [정답은 책 끝에 있습니다.](answers.md#answers-10-traits-and-generics)

> **정리.**
>
> - 제네릭 함수나 타입은 `T` 같은 타입 매개변수를 써서 여러 타입에서 동작합니다.
> - 트레잇은 타입이 가지겠다고 약속하는 메서드의 묶음입니다. `impl Trait for Type` 구문이 그 약속을
>   지킵니다.
> - 트레잇 바운드(`T: Speak` 또는 `&impl Speak`)는 제네릭 타입이 무엇을 할 수 있어야 하는지 말해
>   줍니다.
> - `derive`는 흔한 트레잇을 대신 작성해 줍니다. `Display`는 직접 작성합니다.
> - `'a` 같은 라이프타임 표시는 들어오는 참조자와 나가는 참조자를 이어 줍니다.
