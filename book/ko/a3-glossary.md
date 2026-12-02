<!-- i18n: source=d013b583 status=draft -->

# 용어집

<div class="lede">

이 책에 나오는 낱말의 짧은 정의를 가나다순으로 모았습니다. 숫자는 더 읽을 곳을 알려 줍니다.

</div>

| 용어                               | 뜻                                                                                             | 장                                                              |
|------------------------------------|------------------------------------------------------------------------------------------------|-----------------------------------------------------------------|
| **가변**(mutable)                  | 바꿀 수 있는 것. `mut`로 표시합니다.                                                           | [2](02-values-and-variables.md)                                 |
| **갈래**(arm)                      | `match`의 한 줄: 패턴, `=>`, 그리고 표현식.                                                    | [7](07-enums-and-match.md)                                      |
| **구문**(statement)                | 무언가를 하되 값을 내지 않는 코드. `let x = 5;` 같은 것.                                       | [3](03-functions-and-control-flow.md)                           |
| **구조체**(struct)                 | 이름 있는 필드를 묶는 타입.                                                                    | [6](06-structs-and-methods.md)                                  |
| **드롭**(drop)                     | 소유자가 스코프를 벗어날 때 값을 해제하는 것.                                                  | [4](04-ownership.md)                                            |
| **라이프타임**(lifetime)           | 참조자가 유효한 기간. `'a` 같은 레이블이 함수로 들어가는 참조자와 나오는 참조자를 이어 줍니다. | [10](10-traits-and-generics.md)                                 |
| **매크로**(macro)                  | 코드를 쓰는 코드. 함수처럼 쓰는 매크로는 `println!`처럼 `!`로 끝납니다.                        | [1](01-hello-cargo.md)                                          |
| **메서드**(method)                 | 타입에 속하고 점으로 호출하는 함수.                                                            | [6](06-structs-and-methods.md)                                  |
| **모듈**(module)                   | 크레이트 안에서 이름을 붙인 코드 묶음.                                                         | [12](12-modules-crates-tests.md)                                |
| **반복자**(iterator)               | 항목을 한 번에 하나씩 내주는 것.                                                               | [11](11-closures-and-iterators.md)                              |
| **배열**(array)                    | 한 가지 타입의 값을 고정된 크기로 담은 목록: `[1, 2, 3]`.                                      | [2](02-values-and-variables.md)                                 |
| **복사**(`Copy`)                   | 이동하지 않고 복사되는 타입. 정수가 그 예입니다.                                               | [4](04-ownership.md)                                            |
| **복제**(clone)                    | `.clone()` 메서드로 값의 완전하고 독립적인 복사본을 만드는 것.                                 | [4](04-ownership.md)                                            |
| **불변**(immutable)                | 바꿀 수 없는 것. 변수는 `mut`로 표시하지 않으면 불변입니다.                                    | [2](02-values-and-variables.md)                                 |
| **빌림, 빌리다**(borrow)           | 값을 소유하지 않고 참조자를 통해 사용하는 것.                                                  | [5](05-borrowing.md)                                            |
| **섀도잉**(shadowing)              | 옛 변수의 이름으로 새 변수를 만드는 것.                                                        | [2](02-values-and-variables.md)                                 |
| **소유자**(owner)                  | 값과 그 값의 드롭을 책임지는 하나의 변수.                                                      | [4](04-ownership.md)                                            |
| **스코프**(scope)                  | 변수가 존재하는 코드의 구간. 닫는 `}`까지입니다.                                               | [4](04-ownership.md)                                            |
| **스택**(stack)                    | 크기가 고정된 데이터와 함수 호출을 위한 빠른 메모리 영역.                                      | [4](04-ownership.md)                                            |
| **슬라이스**(slice)                | 목록이나 텍스트의 일부에 대한 참조자: `&s[0..3]`.                                              | [5](05-borrowing.md)                                            |
| **연관 함수**(associated function) | `impl` 블록 안에 있고 `self`가 없으며, `String::from`처럼 `::` 기호로 호출하는 함수.           | [6](06-structs-and-methods.md)                                  |
| **열거자**(variant)                | `enum`의 선택지 하나.                                                                          | [7](07-enums-and-match.md)                                      |
| **열거형**(enum)                   | 여러 열거자 중 하나인 타입.                                                                    | [7](07-enums-and-match.md)                                      |
| **이동**(move)                     | 소유권을 한 변수에서 다른 변수로 넘기는 것. 옛 변수는 쓸 수 없습니다.                          | [4](04-ownership.md)                                            |
| **제네릭**(generic)                | `T` 같은 타입 매개변수를 써서 여러 타입에 동작하는 코드.                                       | [10](10-traits-and-generics.md)                                 |
| **참조자**(reference)              | 값을 소유하지 않고도 그 값에 닿을 수 있게 해 주는 주소. `&x`라고 씁니다.                       | [5](05-borrowing.md)                                            |
| **컴파일러**(compiler)             | 코드를 검사하고 프로그램으로 바꾸는 프로그램(`rustc`).                                         | [1](01-hello-cargo.md)                                          |
| **크레이트**(crate)                | 컴파일의 단위: 프로그램 하나 또는 라이브러리 하나.                                             | [12](12-modules-crates-tests.md)                                |
| **클로저**(closure)                | `\|x\| x + 1`처럼 쓰는, 주변의 변수를 쓸 수 있는 이름 없는 작은 함수.                            | [11](11-closures-and-iterators.md)                              |
| **타입 추론**(type inference)      | 컴파일러가 대신 타입을 알아내는 것.                                                            | [2](02-values-and-variables.md)                                 |
| **튜플**(tuple)                    | 서로 다른 타입일 수도 있는 값의 고정 크기 묶음.                                                | [2](02-values-and-variables.md)                                 |
| **트레잇**(trait)                  | 타입이 가지겠다고 약속하는 메서드의 묶음.                                                      | [10](10-traits-and-generics.md)                                 |
| **트레잇 바운드**(trait bound)     | `T: PartialOrd`처럼 제네릭 타입에 거는 조건.                                                   | [10](10-traits-and-generics.md)                                 |
| **파생**(`derive`)                 | `#[derive(...)]`: 컴파일러에게 흔한 트레잇을 대신 작성해 달라고 요청합니다.                    | [6](06-structs-and-methods.md), [10](10-traits-and-generics.md) |
| **패닉**(panic)                    | 프로그램을 멈추는 비정상 종료로, 버그에 씁니다.                                                | [8](08-collections.md), [9](09-errors.md)                       |
| **패키지**(package)                | `cargo new` 명령이 만드는 것: `Cargo.toml` 파일이 있는 폴더.                                   | [12](12-modules-crates-tests.md)                                |
| **패턴**(pattern)                  | `match`, `if let`, `let`에서 값을 견주는 모양.                                                 | [7](07-enums-and-match.md)                                      |
| **표현식**(expression)             | `a + b`처럼 값을 계산하는 코드.                                                                | [3](03-functions-and-control-flow.md)                           |
| **힙**(heap)                       | 크기를 미리 알 수 없는 데이터를 위한 메모리 영역.                                              | [4](04-ownership.md)                                            |
| **`&str`**                         | 빌린 텍스트 조각; 문자열 리터럴의 타입.                                                        | [5](05-borrowing.md)                                            |
| **Cargo**                          | Rust의 빌드 도구, 패키지 관리자, 테스트 실행기.                                                | [1](01-hello-cargo.md)                                          |
| **`Option`**                       | `Some(value)` 또는 `None`인 `enum`. `null`을 대신하는 Rust의 답입니다.                         | [7](07-enums-and-match.md)                                      |
| **`Result`**                       | `Ok(value)` 또는 `Err(error)`인 `enum`.                                                        | [9](09-errors.md)                                               |
| **`String`**                       | 내가 소유하는, 늘어날 수 있는 텍스트.                                                          | [8](08-collections.md)                                          |
| **`Vec`**                          | 힙에 있는, 늘어나는 목록.                                                                      | [8](08-collections.md)                                          |
