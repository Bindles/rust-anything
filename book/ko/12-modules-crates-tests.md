<!-- i18n: source=611137c1 status=draft -->

# 모듈, 크레이트, 테스트

<div class="lede">

파일 하나에 함수가 쉰 개 들어 있는 프로그램은 읽기 어렵습니다. 이 장에서는 코드를 모듈(module)과
파일로 나누는 방법, 다른 사람이 만든 라이브러리를 쓰는 방법, 그리고 두려움 없이 코드를 바꿀 수
있도록 테스트를 작성하는 방법을 배웁니다.

</div>

> **배울 내용.**
>
> - `mod`, `pub`, `use`가 코드를 정리하는 방식.
> - 프로그램을 여러 파일로 나누는 방법.
> - 라이브러리인 *크레이트*(crate)를 `cargo add` 명령으로 추가하는 방법.
> - `cargo test`로 테스트를 작성하고 실행하는 방법.

## 알아 둘 용어

- **패키지**(package)는 `cargo new`가 만드는 것으로, `Cargo.toml` 파일이 들어 있는 폴더입니다.
- **크레이트**는 컴파일의 단위입니다. 프로그램(`src/main.rs`에서 시작하는 *바이너리 크레이트*(binary
  crate))일 수도 있고, 라이브러리(`src/lib.rs`에서 시작하는 *라이브러리 크레이트*(library crate))일
  수도 있습니다. 패키지에는 크레이트가 하나 이상 들어 있습니다.
- **모듈**은 크레이트 안에서 이름이 붙은 코드 묶음입니다.

## 모듈

모듈은 관련된 항목을 한데 묶고, 그중 어느 것을 바깥에서 볼 수 있게 할지 정합니다. `mod`로 씁니다:

**src/main.rs**

``` rust
mod garden {
    pub fn plant(seed: &str) -> String {
        format!("planted {seed}")
    }

    pub mod vegetables {
        pub fn best() -> &'static str {
            "carrot"
        }
    }
}

fn main() {
    println!("{}", garden::plant("beans"));
    println!("{}", garden::vegetables::best());
}
```

**출력**

``` text
planted beans
carrot
```

모듈은 트리를 이룹니다(그림 16). 폴더 경로를 따라가듯 `::` 기호로 트리를 따라 내려갑니다.

<figure>
<img src="figures/module-tree.svg"
alt="그림 16. 크레이트는 모듈의 트리입니다. 크레이트 자체가 뿌리입니다. crate::kitchen::cook 같은 경로는 트리를 따라 내려가며 함수 하나를 가리킵니다." />
<figcaption aria-hidden="true"><strong>그림 16.</strong> 크레이트는 모듈의 트리입니다. 크레이트
자체가 뿌리입니다. crate::kitchen::cook 같은 경로는 트리를 따라 내려가며 함수 하나를
가리킵니다.</figcaption>
</figure>

### 항목은 기본적으로 비공개

> **먼저 예측해 보세요.**
>
> `plant`는 `pub` 없이 쓰여 있습니다. `main`은 `garden` 모듈 밖에 있으면서 그 함수를 호출합니다.
> 컴파일될까요?

**src/main.rs**

``` rust
mod garden {
    fn plant() {
        println!("planting");
    }
}

fn main() {
    garden::plant();
}
```

**컴파일러의 메시지**

``` text
error[E0603]: function `plant` is private
 --> src/main.rs:8:13
  |
8 |     garden::plant();
  |             ^^^^^ private function
  |
note: the function `plant` is defined here
 --> src/main.rs:2:5
  |
2 |     fn plant() {
  |     ^^^^^^^^^^
```

모듈 안의 항목은 비공개입니다. 바깥의 코드는 그 항목에 닿을 수 없습니다. 공개하려면 `pub`를
붙입니다. 이것은 좋은 기본값입니다. 모듈은 도우미 함수를 숨겨 두고, 프로그램의 나머지에는 작고
깔끔한 함수 몇 개만 보여 줄 수 있습니다.

### use로 이름 줄이기

긴 경로를 매번 쓰기는 번거롭습니다. `use`는 이름을 스코프(scope)로 가져옵니다:

**src/main.rs**

``` rust
mod shapes {
    pub fn square(n: u32) -> u32 {
        n * n
    }

    pub fn cube(n: u32) -> u32 {
        n * square(n)
    }
}

use shapes::cube;

fn main() {
    println!("{}", cube(3));
    println!("{}", shapes::square(4));
}
```

**출력**

``` text
27
16
```

`std::collections::HashMap`을 가져올 때 이미 `use`를 써 보았습니다. 모듈 안에서 `super::` 경로는
“바로 위의 모듈”을, `crate::` 경로는 “이 크레이트의 뿌리”를 뜻합니다.

## 파일로 나누기

모듈이 커지면 모듈에 파일을 따로 줍니다. 코드를 `src/garden.rs`에 넣고, `src/main.rs`에는 중괄호
대신 세미콜론을 붙인 `mod garden;` 줄을 씁니다. 그러면 Rust가 파일을 알아서 불러옵니다.

``` text
my_project/
├── Cargo.toml
└── src/
    ├── main.rs      mod garden; 줄이 있는 파일
    └── garden.rs    garden 모듈의 코드가 있는 파일
```

**src/garden.rs**

``` rust
pub fn plant(seed: &str) -> String {
    format!("planted {seed}")
}
```

**src/main.rs**

``` rust
mod garden;

fn main() {
    println!("{}", garden::plant("beans"));
}
```

코드는 `mod garden { ... }` 안에 있던 그대로이고, 자리만 옮겼습니다. 중괄호가 파일로 바뀐 것이며,
`garden::plant` 호출은 여전히 동작합니다.

## 라이브러리 사용하기

Rust의 라이브러리는 크레이트라고 부르며, [crates.io](https://crates.io)에서 공유됩니다. `cargo add`
명령으로 추가합니다. 예로 반복자 메서드를 더 많이 제공하는 라이브러리인 `itertools`를 써 보겠습니다.

**터미널**

``` bash
cargo new greeter
cd greeter
cargo add itertools
```

Cargo가 `Cargo.toml` 파일을 대신 고쳐 줍니다:

**Cargo.toml**

``` toml
[dependencies]
itertools = "0.15.0"
```

이 글을 읽을 때는 버전 번호가 더 높을 수 있으며, 괜찮습니다. 이제 `src/main.rs`에서 사용합니다:

**src/main.rs**

``` rust
use itertools::Itertools;

fn main() {
    let numbers = [1, 2, 3];
    println!("{}", numbers.iter().join(", "));
}
```

**터미널**

``` bash
cargo run
```

**출력**

``` text
   Compiling either v1.19.0
   Compiling itertools v0.15.0
   Compiling greeter v0.1.0 (/home/you/greeter)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.76s
     Running `target/debug/greeter`
1, 2, 3
```

Cargo는 이 크레이트와, 이 크레이트가 의존하는 크레이트를 내려받아 컴파일하고, 프로그램을
실행했습니다. 첫 빌드는 더 오래 걸리고, 이후 빌드는 앞서 한 작업을 재사용합니다. Cargo는
`Cargo.lock` 파일도 만들었습니다. 이 파일에는 사용한 정확한 버전이 기록되므로, 내일도 같은 빌드가
나옵니다.

> **주의.**
>
> 크레이트는 남이 쓴 코드이며, 내 코드와 같은 권한으로 실행됩니다. 널리 쓰이고 꾸준히 관리되는
> 크레이트를 고르고, [docs.rs](https://docs.rs)에서 문서를 읽고, 의존성(dependency) 목록을 짧게
> 유지하세요.

## 테스트

테스트는 다른 코드가 제대로 동작하는지 확인하는 함수입니다. Rust에는 테스트가 기본으로 들어 있어서
별도의 라이브러리가 필요 없습니다. 함수에 `#[test]` 표시를 붙이고, 비교에는
`assert_eq!(left, right)` 매크로를 씁니다. 테스트는 끝까지 실행되면 통과하고, 패닉에 빠지면
실패합니다.

테스트는 같은 파일의 맨 아래에 있는 모듈에 두는 것이 보통입니다. 이 모듈에 `#[cfg(test)]` 표시를
붙이면 테스트할 때만 빌드됩니다:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -5);
    }
}
```

`use super::*;` 구문은 위 모듈의 모든 것을 테스트 안으로 가져옵니다. 다음 명령으로 테스트를
실행합니다:

**터미널**

``` bash
cargo test
```

**출력**

``` text
running 2 tests
test tests::adds_two_numbers ... ok
test tests::adds_negative_numbers ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

(`cargo test`는 컴파일과 테스트 위치에 대한 줄을 몇 줄 더 출력합니다. 여기에는 중요한 줄만
실었습니다.) 이제 하나를 일부러 깨뜨려 봅니다. 두 번째 테스트의 기댓값을 `-6` 값으로 바꿉니다:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -6);
    }
}
```

**컴파일러의 메시지**

``` text
test tests::adds_negative_numbers ... FAILED
assertion `left == right` failed
left: -5
right: -6
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

좋은 실패 메시지는 테스트의 이름, 몇 번째 줄인지, 그리고 두 값을 모두 알려 줍니다. 테스트 하나가
실패해도 나머지 테스트는 멈추지 않는다는 점을 눈여겨보세요. 숫자를 고치고 다시 실행하면 그 줄이
초록색으로 돌아옵니다.

> **팁.**
>
> 버그를 찾으면 테스트를 작성하세요. 먼저 그 버그 때문에 실패하는 테스트를 쓰고, 통과할 때까지
> 코드를 고칩니다. 그러면 그 버그가 아무도 모르게 되돌아오는 일은 없습니다. 이 책의 뒷부분에서 가장
> 큰 예는 [13](13-project-wordfreq.md)장으로, 테스트 덕분에 자신 있게 코드를 바꿀 수 있습니다.

`#[should_panic]` 표시를 쓰면 무언가 잘못되는 경우도 테스트할 수 있고, 테스트가 `Result`를 반환하게
하면 테스트 안에서 `?` 연산자를 쓸 수 있습니다. 지금은 `assert_eq!` 매크로와 `assert!` 매크로로
대부분 충분합니다.

> **다른 언어에서 오신 분께.**
>
> - **JavaScript:** `cargo test`는 Jest나 Vitest처럼 처음부터 내장되어 있습니다. **Python:**
>   `pytest`와 비슷하며, 테스트가 코드 바로 옆에 있습니다.
> - **Java:** `mod tests` 모듈은 같은 파일 안에 있는 JUnit 클래스와 비슷합니다. **Go:** `go test`와
>   같은 발상입니다.
> - **npm, pip, Maven:** `Cargo.toml` 파일이 `package.json`에 해당하고, `Cargo.lock` 파일이
>   `package-lock.json`에 해당합니다.

## 줄을 올바른 순서로

> **줄을 올바른 순서로.**
>
> 이 프로그램에는 공개 함수가 하나 있는 모듈이 있고, `main`이 `use`를 통해 그 함수를 호출합니다.
> 줄을 올바른 순서로 놓으세요.
>
> ``` text
>     pub fn hello() -> &'static str {
> mod greet {
> use greet::hello;
> }
>     }
> fn main() {
>         "hello"
> }
>     println!("{}", hello());
> ```

## 직접 해 보기

> **직접 해 보기.**
>
> 1.  `garden::vegetables`에서 `pub`를 지우고 에러를 읽어 보세요.
> 2.  (모듈 예제 안의) `cube`를 검사하는 `#[test]` 함수를 추가하고 `cargo test`를 실행해 보세요.
> 3.  새 프로젝트에서 `cargo add fastrand` 명령을 실행하고, `Cargo.toml` 파일에서 무엇이 바뀌었는지
>     보세요.
> 4.  실패할 것으로 예상하는 테스트를 쓰고, 실패 메시지 전체를 읽어 보세요.

## 만들어 보기

> **만들어 보기.**
>
> `temperature` 모듈이 있는 프로젝트를 만드세요. 이 모듈에는 [2](02-values-and-variables.md)장에서
> 만든 공개 함수 `c_to_f`와 `f_to_c`가 있습니다. 모듈을 자기만의 파일로 옮기세요. 그리고 테스트
> 모듈을 추가해서 `c_to_f(100.0) == 212.0`인지 확인하고, 변환했다가 다시 되돌려도 같은 값이 나오는지
> 확인하세요(`0.0`처럼 부동소수점에서 정확하게 표현되는 값으로 해 보세요).

## 스스로 확인

> **스스로 확인.**
>
> 1.  패키지, 크레이트, 모듈은 어떻게 다릅니까?
> 2.  모듈 안의 항목은 기본적으로 공개입니까, 비공개입니까? 이를 바꾸려면 어떻게 합니까?
> 3.  `use`는 무엇을 합니까?
> 4.  프로젝트에 라이브러리를 추가하는 명령은 무엇입니까?
> 5.  `#[cfg(test)]` 표시는 무엇을 합니까?
> 6.  *[10](10-traits-and-generics.md)장에서:* 트레잇 바운드란 무엇입니까?
> 7.  *[11](11-closures-and-iterators.md)장에서:* `.collect()` 메서드는 무엇을 합니까?
>
> [정답은 책 끝에 있습니다.](answers.md#answers-12-modules-crates-tests)

> **정리.**
>
> - 패키지에는 크레이트가 들어 있습니다. 크레이트는 모듈의 트리입니다. 경로는 `::` 기호로 이어
>   씁니다.
> - 항목은 `pub`를 쓰기 전까지 비공개입니다. `use`는 경로를 줄여 줍니다.
> - `mod name;` 구문은 `name.rs` 파일에서 모듈을 불러옵니다.
> - `cargo add` 명령은 라이브러리를 추가합니다. `Cargo.lock` 파일은 정확한 버전을 고정합니다.
> - `#[test]` 표시와 `assert_eq!` 매크로로 테스트를 작성합니다. `cargo test`는 테스트를 모두
>   실행합니다.
