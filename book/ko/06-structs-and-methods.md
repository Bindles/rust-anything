<!-- i18n: source=c739cd00 status=draft -->

# 구조체와 메서드

<div class="lede">

숫자와 텍스트만으로는 대부분의 프로그램에 부족합니다. 은행 계좌에는 소유자와 잔액이 있습니다. 책에는
제목과 쪽수가 있습니다. *구조체*(struct)를 쓰면 관련된 값을 하나의 이름 아래 묶고, 거기에 동작을 줄
수 있습니다.

</div>

> **배울 내용.**
>
> - 구조체를 정의하고 그 값을 만드는 방법.
> - 디버깅을 위해 구조체를 출력하는 방법.
> - `impl` 블록으로 메서드(method)와 연관 함수(associated function)를 추가하는 방법.
> - `&self`, `&mut self`, `self`가 소유권(ownership)과 빌림(borrowing)에 어떻게 이어지는지.

## 구조체로 데이터 묶기

**구조체**는 직접 설계하는 타입입니다. **필드**(field)를 나열하는데, 필드마다 이름과 타입이
있습니다.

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

**출력**

``` text
The Rust Programming Language has 560 pages
finished? false
```

값을 만들려면 구조체의 이름을 쓰고 모든 필드에 값을 줍니다. 순서는 상관없습니다. 필드에는 점으로
접근합니다.

필드를 바꾸려면 변수 전체가 `mut`이어야 합니다. Rust는 필드 하나만 따로 가변으로 표시하게 해 주지
않습니다.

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

**출력**

``` text
Dune (412 pages) finished: true
```

변수의 이름이 필드의 이름과 같으면 이름을 한 번만 써도 됩니다. 이것을 *필드 초기화 축약법*(field
init shorthand)이라고 합니다.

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

**출력**

``` text
(3, 4)
```

### 구조체는 필드를 소유합니다

구조체는 안에 있는 값을 *소유*합니다. 위의 `Book`은 `title` 문자열을 소유합니다. `Book`이 드롭되면
`title`도 함께 드롭됩니다. [4](04-ownership.md)장의 규칙이 모두 그대로 적용됩니다. 구조체를 이동하면
그 안의 모든 것이 함께 이동하고, 구조체는 직접 `Copy`를 요청했고 모든 필드가 `Copy`인 경우에만
`Copy`가 됩니다.

## 구조체 출력하기

`println!("{}", book)` 코드를 써 보면 컴파일되지 않습니다. Rust가 `Book`을 어떤 모양으로 보여 줄지
모르기 때문입니다. 디버깅을 위해서는 구조체 위에 한 줄을 추가합니다. `#[derive(Debug)]`입니다.
컴파일러에게 대신 코드를 작성해 달라고 요청하는 줄입니다. 그다음에는 `{:?}` 형식을 쓰고, 여러 줄로
펼쳐 보려면 `{:#?}` 형식을 씁니다.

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

**출력**

``` text
Book { title: "Dune", pages: 412 }
Book {
    title: "Dune",
    pages: 412,
}
Dune / 412
```

## 메서드

**메서드**는 구조체에 속한 함수입니다. 메서드는 `impl` 블록 안에 씁니다(`impl` 키워드는
*implementation*, 즉 구현의 줄임말입니다). 메서드의 첫 번째 매개변수는 항상 `self`이며, 메서드를
호출한 대상 값을 나타냅니다.

> **먼저 예측해 보세요.**
>
> 이 코드에는 `area`라는 메서드가 있습니다. 실행하기 전에 무엇을 출력할지 먼저 생각해 보세요.
> `self`가 쓰인 세 가지 방식을 살펴보세요. 각각 무슨 뜻일까요?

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

**출력**

``` text
area = 1500
can hold small? true
after grow: 35 x 55
```

메서드는 점으로 호출합니다: `big.area()`. Rust가 `big`을 `self`로 대신 넘겨 줍니다. `self`의 세 가지
형태는 소유권 규칙이 새로운 모습으로 나타난 것입니다.

| 표기        | 의미                                            | 장  |
|-------------|-------------------------------------------------|-----|
| `&self`     | 값을 **읽기** 위해 빌립니다.                    | 5   |
| `&mut self` | 값을 **바꾸기** 위해 빌립니다.                  | 5   |
| `self`      | 값을 **가져갑니다**. 호출한 쪽은 값을 잃습니다. | 4   |

대부분의 메서드는 `&self` 형태를 씁니다. 값을 바꾸는 메서드에는 `&mut self` 형태를 쓰고, `self`
형태는 드물게 씁니다. 예를 들어 메서드가 값을 다른 무언가로 바꿀 때입니다.

## 연관 함수

`impl` 블록 안에 있으면서 `self`가 **없는** 함수는 *연관 함수*입니다. 타입의 이름과 `::` 기호로
호출합니다. 대표적인 예는 값을 만드는 함수이고, 이름은 흔히 `new`입니다. 이미 하나를 써 보았습니다.
`String::from`입니다.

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

**출력**

``` text
Rectangle { width: 3, height: 4 } Rectangle { width: 5, height: 5 }
3 x 5
```

`impl` 블록은 원하는 만큼 둘 수 있습니다. 관련된 함수끼리 묶을 때 유용합니다.

> **다른 언어에서 오신 분께.**
>
> - **Python:** `&self`는 `self`와 비슷하지만, Rust에서는 메서드가 값을 읽는지, 바꾸는지,
>   소비하는지를 표시합니다. `__init__` 메서드는 없습니다. 구조체는 필드로 직접 만들며, `new`는
>   관례일 뿐입니다.
> - **JavaScript와 Java:** Rust에는 클래스도 상속도 없습니다. 구조체는 데이터를 담고, `impl` 블록이
>   메서드를 더합니다. 타입 사이에서 동작을 공유할 때는 [10](10-traits-and-generics.md)장에서
>   *트레잇*(trait)을 쓰게 됩니다.
> - **C와 C++:** 구조체는 C의 구조체와 비슷하고, `impl` 블록은 멤버 함수와 비슷합니다. 숨겨진
>   포인터는 없습니다. `&self`를 명시적으로 씁니다.

## 튜플 구조체

구조체는 이름 없는 필드를 가질 수도 있습니다. 전체에는 이름이 있으면 좋지만 각 부분의 이름은 필요
없을 때 편리합니다.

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

**출력**

``` text
2.5 m
rgb(255, 165, 0)
```

`Meters` 타입과 일반 `f64` 타입은 서로 다르므로, 거리가 필요한 자리에 숫자 하나를 그대로 넘길 수
없습니다.

## 줄을 올바른 순서로

> **줄을 올바른 순서로.**
>
> 이 프로그램은 `increment` 메서드를 가진 `Counter`를 정의한 다음 사용합니다. 줄을 올바른 순서로
> 놓아 보세요.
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

## 직접 해 보기

> **직접 해 보기.**
>
> 1.  `Book`에 `#[derive(Debug)]` 줄을 추가하고 `{:#?}` 형식으로 출력해 보세요.
> 2.  `Book`에 `fn is_long(&self) -> bool` 메서드를 추가해, 500쪽을 넘으면 `true`를 반환하게 하세요.
> 3.  `grow`가 `&mut self` 대신 `&self` 형태를 받도록 바꾸고 에러를 읽어 보세요.
> 4.  `Book`에 `fn finish(&mut self)` 메서드를 추가해 `finished`를 `true`로 설정하세요.

## 만들어 보기

> **만들어 보기.**
>
> `owner: String` 필드와 `balance: i64` 필드를 가진 `BankAccount` 구조체를 만드세요.
>
> - `BankAccount::new(owner: &str) -> BankAccount` 함수는 `0`에서 시작합니다. (`owner.to_string()`
>   메서드를 사용하세요.)
> - `deposit(&mut self, amount: i64)` 메서드는 잔액에 더합니다.
> - `withdraw(&mut self, amount: i64) -> bool` 메서드는 잔액에서 빼고, 돈이 충분할 때만 `true`를
>   반환합니다. 그렇지 않으면 아무것도 바꾸지 않고 `false`를 반환합니다.
> - `describe(&self) -> String` 메서드는 `Ada: 80` 같은 텍스트를 반환합니다.
>   (`format!("{}: {}", ...)` 매크로를 사용하세요. `println!` 매크로처럼 동작하지만 `String`을
>   반환합니다.)
>
> 계좌를 하나 만들고, 입금을 몇 번 하고, 실패하는 출금을 한 번 해 본 뒤 결과를 출력하세요.

## 스스로 확인

> **스스로 확인.**
>
> 1.  메서드와 연관 함수는 무엇이 다릅니까?
> 2.  첫 번째 매개변수의 세 가지 형태는 무엇이며, 각각 소유권에 어떤 의미입니까?
> 3.  `{:?}` 형식이 동작하려면 구조체 위에 무엇을 추가합니까?
> 4.  구조체의 필드 하나만 가변으로 만들 수 있습니까?
> 5.  *[5](05-borrowing.md)장에서:* `big`을 평범한 `let`으로 만들었다면 왜 `big.grow(5)` 메서드를
>     호출할 수 없습니까?
> 6.  *[4](04-ownership.md)장에서:* 함수가 `book: Book` 매개변수를 값으로 받으면 내 변수는 어떻게
>     됩니까?
>
> [정답은 책 끝에 있습니다.](answers.md#answers-06-structs-and-methods)

> **정리.**
>
> - 구조체는 이름 붙은 필드를 하나의 타입으로 묶습니다. 구조체는 안에 있는 것을 소유합니다.
> - `#[derive(Debug)]` 덕분에 `{:?}` 형식과 `{:#?}` 형식으로 출력할 수 있습니다.
> - 메서드는 `impl` 블록 안에 있습니다. `&self` 형태는 읽고, `&mut self` 형태는 바꾸고, `self`
>   형태는 소비합니다.
> - `new`처럼 `self`가 없는 함수는 `::` 기호로 호출합니다.
