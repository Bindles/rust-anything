<!-- i18n: source=e6fe90b8 status=draft -->

# 참조자와 빌림

<div class="lede">

지난 장은 문제 하나로 끝났습니다. 값을 함수에 넘기면 그 값을 잃어버린다는 것입니다. 해결책은 함수가
값을 대신 *빌리게* 하는 것입니다. 빌림에는 단순한 규칙이 하나 있고, 앞으로 보게 될 빌림 에러
대부분은 이 규칙을 어겨서 생깁니다.

</div>

> **배울 내용.**
>
> - `&` 기호가 만드는 참조자(reference)로, 코드가 값을 소유하지 않고 들여다보는 방법.
> - `&mut` 기호가 만드는 가변 참조자(mutable reference)로, 코드가 빌린 값을 바꾸는 방법과, 가변
>   참조자가 한 번에 하나만 존재할 수 있는 이유.
> - 규칙: 읽는 쪽(reader)이 여럿이거나, 쓰는 쪽(writer)이 하나이며, 둘 다는 절대 안 됩니다.
> - 슬라이스(slice)란 무엇이며, 텍스트 매개변수에 `&str` 타입이 알맞은 이유.

## 빌림: 보기만 하고, 가져가지 않기

**참조자**는 다른 누군가가 소유한 값에 닿기 위해 따라갈 수 있는 주소입니다. `&` 기호로 만듭니다.
참조자를 만드는 일을 **빌림**(borrowing)이라고 합니다. 도서관에서 빌린 책처럼, 사용할 수는 있지만
다시 돌려주어야 합니다. 소유하는 것은 아닙니다.

이 프로그램을 [4](04-ownership.md)장 끝의 번거로운 프로그램과 비교해 보세요.

**src/main.rs**

``` rust
fn length(s: &String) -> usize {
    s.len()
}

fn main() {
    let name = String::from("Ada Lovelace");
    let n = length(&name);
    println!("'{name}' has {n} bytes");
}
```

**출력**

``` text
'Ada Lovelace' has 12 bytes
```

작은 표시 두 개가 모든 일을 합니다. 호출에서 `&name` 부분은 `name` 변수를 함수에 *빌려 줍니다*.
시그니처에서 `s: &String` 부분은 매개변수가 `String`에 대한 참조자라고 말합니다. `length` 함수가
끝나면 `s`는 스코프를 벗어나지만, 텍스트를 소유하고 있지 않으므로 아무것도 드롭되지 않습니다. 호출이
끝난 뒤에도 `main`이 여전히 `name` 변수를 소유하고 있으므로 출력할 수 있습니다.

*빌린다*는 말은 정확합니다. 소유자는 내내 소유자로 남습니다.

## 빌린 값 바꾸기

> **먼저 예측해 보세요.**
>
> 이 함수는 빌린 문자열에 느낌표를 붙이려 합니다. 컴파일될까요?

**src/main.rs**

``` rust
fn add_exclaim(s: &String) {
    s.push('!');
}

fn main() {
    let s = String::from("hi");
    add_exclaim(&s);
}
```

**컴파일러의 메시지**

``` text
error[E0596]: cannot borrow `*s` as mutable, as it is behind a `&` reference
 --> src/main.rs:2:5
  |
2 |     s.push('!');
  |     ^ `s` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
1 | fn add_exclaim(s: &mut String) {
  |                    +++
```

평범한 `&` 참조자는 읽기 전용입니다. `mut`를 쓰지 않으면 변수가 고정되어 있는 것과 같습니다. 빌린
값을 바꾸려면 **가변 참조자**인 `&mut` 참조자가 필요합니다. 변수, 호출, 매개변수가 모두 그렇게
밝혀야 합니다.

**src/main.rs**

``` rust
fn add_exclaim(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut s = String::from("hi");
    add_exclaim(&mut s);
    add_exclaim(&mut s);
    println!("{s}");
}
```

**출력**

``` text
hi!!
```

`mut`가 세 곳에 나옵니다. 변수(`let mut s`), 호출(`&mut s`), 매개변수(`&mut String`)입니다. 일부러
그렇게 만든 것입니다. 호출만 봐도 `s`가 바뀔 수 있다는 것을 읽는 사람이 알 수 있습니다.

## 규칙: 읽는 쪽이 여럿이거나, 쓰는 쪽이 하나

Rust의 참조자를 안전하게 만드는 규칙이 여기 있습니다. 어느 순간에든 다음 둘 중 하나만 가질 수
있습니다.

- **`&` 참조자 여러 개**(읽는 쪽), **또는**
- **`&mut` 참조자 정확히 하나**(쓰는 쪽).

그리고 둘을 동시에 가질 수는 없습니다.

게시판과 같은 생각입니다. 여러 사람이 함께 읽을 수 있습니다. 한 사람이 게시판을 새로 칠하는 동안에는
다른 누구도 읽거나 칠해서는 안 됩니다. 엉망인 모습을 보게 되기 때문입니다. Rust는 이 규칙을
프로그램을 컴파일할 때 검사하므로, 실행할 때는 비용이 전혀 들지 않습니다.

이 규칙을 일부러 어겨 보겠습니다. (개념은 먼저 그림 10에서 볼 수 있습니다.)

<figure>
<img src="figures/borrow-timeline.svg"
alt="그림 10. v로 할 수 있는 일, 줄마다. 참조자 first가 살아 있는 동안(예제의 두 번째 줄과 세 번째 줄) v는 읽을 수만 있고 바꿀 수는 없습니다. first를 마지막으로 사용한 뒤에는 v를 다시 온전히 사용할 수 있습니다." />
<figcaption aria-hidden="true"><strong>그림 10.</strong> v로 할 수 있는 일, 줄마다. 참조자 first가
살아 있는 동안(예제의 두 번째 줄과 세 번째 줄) v는 읽을 수만 있고 바꿀 수는 없습니다. first를
마지막으로 사용한 뒤에는 v를 다시 온전히 사용할 수 있습니다.</figcaption>
</figure>

> **먼저 예측해 보세요.**
>
> `first`는 `v`의 첫 번째 항목에 대한 참조자입니다. 그다음 `v`가 바뀌고, 그다음 `first`가
> 출력됩니다. 컴파일될까요? 안 된다고 생각한다면, 컴파일러는 어느 줄을 탓할까요?

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

**컴파일러의 메시지**

``` text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let first = &v[0];
  |                  - immutable borrow occurs here
4 |     v.push(4);
  |     ^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

이것이 왜 위험합니까? `push` 메서드는 공간이 더 필요할 수 있어서, 숫자 전체를 메모리의 새 자리로
옮기고 옛 자리를 해제할 수 있습니다. 그러면 `first`는 해제된 메모리를 가리키게 됩니다. C나 C++에서는
이 코드가 컴파일되고, 가끔 비정상 종료됩니다. Rust에서는 빌드할 수 없습니다.

에러는 이번에도 세 줄로 이야기를 들려줍니다. 읽는 쪽이 만들어진 곳(3줄), 쓰는 쪽이 시작하려는
곳(4줄), 읽는 쪽이 **다시 사용되는** 곳(5줄)입니다. 마지막 줄이 중요합니다. 빌림은 만들어진 곳에서
**마지막 사용**까지 이어지고, 블록의 끝까지 이어지는 것이 아닙니다. `println!` 매크로를 `push` 호출
위로 옮기면 프로그램이 컴파일됩니다.

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    println!("{first}");
    v.push(4);
    println!("{:?}", v);
}
```

**출력**

``` text
1
[1, 2, 3, 4]
```

쓰는 쪽 둘이 동시에 있어도 같은 규칙을 어깁니다.

**src/main.rs**

``` rust
fn main() {
    let mut s = String::from("hi");
    let a = &mut s;
    let b = &mut s;
    a.push('1');
    b.push('2');
}
```

**컴파일러의 메시지**

``` text
error[E0499]: cannot borrow `s` as mutable more than once at a time
 --> src/main.rs:4:13
  |
3 |     let a = &mut s;
  |             ------ first mutable borrow occurs here
4 |     let b = &mut s;
  |             ^^^^^^ second mutable borrow occurs here
5 |     a.push('1');
  |     - first borrow later used here
```

> **기억해 둘 그림.**
>
> **각 변수에 권한(permission)이 있다고 생각하세요.** 값을 소유하고 `mut`로 선언한 변수는 *읽기*,
> *쓰기*, *소유*의 세 가지 권한을 가집니다. 그 변수에 대한 `&` 참조자가 살아 있는 동안에는 쓰기
> 권한을 잃고, 값을 내줄 권한(값을 이동하거나 드롭할 권한)도 잃습니다. `&mut` 참조자가 살아 있는
> 동안에는 그 참조자가 끝날 때까지 모든 권한을 잃습니다. 참조자의 마지막 사용이 지나면 권한이
> 돌아옵니다.
>
> 이 사고방식은 Brown University의 연구에서 나왔습니다. 소유권을 권한으로 가르친 장을 읽은 독자가,
> 원래의 장을 읽은 독자보다 소유권 시험에서 더 높은 점수를 받았습니다(Crichton, Gray and
> Krishnamurthi, 2023). 위의 그림에서도 같은 방식으로 이 사고방식을 씁니다.

> **다른 언어에서 오신 분께.**
>
> - **C와 C++:** Rust의 참조자는 포인터나 C++의 참조자와 비슷합니다. 다만 항상 유효하고, 위의 규칙을
>   컴파일러가 검사한다는 점이 다릅니다. 이 규칙이 막아 주는 버그는 반복자 무효화, 해제 후 사용,
>   데이터 레이스입니다.
> - **Python, JavaScript, Java:** 이 언어들에서는 객체 변수가 모두 이미 참조자이고, 누구든 언제든
>   객체를 바꿀 수 있습니다. Rust는 누가 무엇을 바꿀 수 있는지 직접 밝히게 하고, 그것을 검사합니다.

## 참조자는 소유자보다 오래 살 수 없습니다

보장이 하나 더 있습니다. 참조자는 이미 드롭된 것을 절대 가리킬 수 없습니다.

**src/main.rs**

``` rust
fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("{r}");
}
```

**컴파일러의 메시지**

``` text
error[E0597]: `x` does not live long enough
 --> src/main.rs:5:13
  |
4 |         let x = 5;
  |             - binding `x` declared here
5 |         r = &x;
  |             ^^ borrowed value does not live long enough
6 |     }
  |     - `x` dropped here while still borrowed
7 |     println!("{r}");
  |                - borrow later used here
```

`x`는 안쪽 중괄호 안에서만 존재합니다. 블록이 끝나면 `x`는 드롭됩니다. 그러면 `r`은 아무것도 없는
곳을 가리키게 됩니다. Rust는 이 프로그램을 거부합니다. C에서는 이 코드가 컴파일되고, 쓰레기 값을
출력하거나 비정상 종료됩니다.

## 슬라이스: 데이터를 들여다보는 창

**슬라이스**는 연속된 데이터의 일부에 대한 참조자입니다. 시작을 가리키는 포인터와 길이를 가지고
있으며, 아무것도 소유하지 않습니다.

**src/main.rs**

``` rust
fn main() {
    let text = String::from("hello world");
    let hello = &text[0..5];
    let world = &text[6..11];
    println!("{hello}|{world}");

    let numbers = [10, 20, 30, 40, 50];
    let middle = &numbers[1..4];
    println!("{:?}", middle);
}
```

**출력**

``` text
hello|world
[20, 30, 40]
```

`&text[0..5]` 표현식은 “바이트 0부터 5 직전까지(5는 포함하지 않음)”를 뜻합니다. `hello`의 타입은
`&str`입니다. *빌린 텍스트 조각*이라는 뜻입니다. `middle`의 타입은 `&[i32]`입니다. *`i32` 배열에서
빌린 한 조각*이라는 뜻입니다.

슬라이스는 실제로 있는 버그 하나를 고쳐 줍니다. 다음은 첫 번째 공백의 **위치**를 반환해서 첫 단어를
찾는 함수입니다.

**src/main.rs**

``` rust
fn first_word_end(s: &String) -> usize {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return i;
        }
    }
    s.len()
}

fn main() {
    let mut s = String::from("hello world");
    let end = first_word_end(&s);
    s.clear();
    println!("end = {end}, but s is now {:?}", s);
}
```

**출력**

``` text
end = 5, but s is now ""
```

이 프로그램은 컴파일되지만 틀립니다. `end` 변수는 `s`와 아무 연결이 없는 숫자이므로, `s`를 비운
뒤에도 그대로 5입니다. 이 값으로 `s`를 슬라이스하면 패닉이 발생합니다. 빈 문자열의 끝보다 뒤에 있는
위치이기 때문입니다. 그 숫자가 `s`에 속한다는 사실을 컴파일러는 알 수 없습니다. 대신 슬라이스를
반환해 봅니다.

**src/main.rs**

``` rust
fn first_word(s: &str) -> &str {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    s
}

fn main() {
    let mut s = String::from("hello world");
    let word = first_word(&s);
    s.clear();
    println!("{word}");
}
```

**컴파일러의 메시지**

``` text
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  --> src/main.rs:13:5
   |
12 |     let word = first_word(&s);
   |                           -- immutable borrow occurs here
13 |     s.clear();
   |     ^^^^^^^^^ mutable borrow occurs here
14 |     println!("{word}");
   |                ---- immutable borrow later used here
```

이제 앞에서 본 같은 규칙이 버그를 잡아냅니다. `word`는 `s`를 읽는 쪽이고, `clear` 메서드는 쓰는
쪽인데, 읽는 쪽이 아직 사용될 예정입니다. 조용히 지나가던 실수가 이제는 컴파일 에러가 되었고, 왜
그런지 알려 주는 메시지가 붙습니다.

(이 함수에서 `&s[..i]` 표현식은 “처음부터 `i` 직전까지”를 뜻합니다. 반환 타입 `&str`에는
매개변수와의 숨은 연결이 있습니다. 결과가 `s`에서 빌린 것이라는 점입니다. 이렇게 간단한 경우에는
컴파일러가 알아서 채워 줍니다. 더 자세한 이야기는 [부록 D](a4-next-steps.md)에서 합니다.)

### 텍스트 매개변수에는 `&str` 쓰기

`"hello"` 같은 문자열 리터럴의 타입은 `&str`입니다. 프로그램 자체에 들어 있는 슬라이스입니다. 완전한
타입은 `&'static str`이고, `'static` 표시는 텍스트가 프로그램이 끝날 때까지 남아 있다는 뜻입니다.
`&str` 타입을 받는 함수는 리터럴, `String`의 일부, 그리고 `&`로 빌린 `String` 전체를 모두 받습니다.

**src/main.rs**

``` rust
fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let owned = String::from("rust");
    println!("{}", shout("literal"));
    println!("{}", shout(&owned));
    println!("{}", shout(&owned[0..2]));
}
```

**출력**

``` text
LITERAL
RUST
RU
```

그러니 읽기만 하는 매개변수에는 `&String` 타입보다 `&str` 타입을, `&Vec<T>` 타입보다 `&[T]` 타입을
사용하는 것이 좋습니다. 함수를 더 많은 곳에서 사용할 수 있고, 비용도 들지 않습니다.

## 줄을 올바른 순서로

> **줄을 올바른 순서로.**
>
> 이 프로그램은 `String`을 끝에 단어를 추가하는 함수에 빌려 준 다음 출력합니다. 줄을 올바른 순서로
> 놓으세요.
>
> ``` text
>     println!("{text}");
> fn main() {
>     s.push_str(" world");
> }
>     add_world(&mut text);
>     let mut text = String::from("hello");
> fn add_world(s: &mut String) {
> }
> ```

## 직접 해 보기

> **직접 해 보기.**
>
> 1.  `first`와 `push` 예제에서 `v.push(4)` 호출을 `let first = &v[0];` 줄 위로 옮겨 보세요.
>     컴파일됩니까? 왜 그렇습니까?
> 2.  같은 `String`에 대한 `&` 참조자 두 개를 동시에 만들어 둘 다 출력해 보세요. 동작합니다. 왜
>     규칙을 어기지 않습니까?
> 3.  같은 값에 `&` 참조자 하나와 `&mut` 참조자 하나를 만든 다음 둘 다 사용해 보세요. 에러를 읽어
>     보세요.
> 4.  `numbers: &[i32]` 매개변수를 가진 함수에 배열의 슬라이스를 넘겨 보세요.

## 만들어 보기

> **만들어 보기.**
>
> `fn longest_word(text: &str) -> &str` 함수를 작성하세요. 이 함수는 텍스트에서 가장 긴 단어를
> 반환합니다. 단어를 차례로 훑으려면 `text.split_whitespace()` 메서드를 쓰세요. 그런 다음 리터럴과
> `String`에 대해 각각 호출해 보세요.
>
> 텍스트를 제자리에서 대문자로 바꾸는 `fn make_loud(s: &mut String)` 함수를 작성하세요.
> (`*s = s.to_uppercase();` 구문을 쓰세요. `*` 기호는 “`s`가 가리키는 값”이라는 뜻입니다.)

## 스스로 확인

> **스스로 확인.**
>
> 1.  `&` 참조자와 `&mut` 참조자의 차이는 무엇입니까?
> 2.  빌림 규칙을 한 문장으로 말해 보세요.
> 3.  `let first = &v[0]; v.push(4); println!("{first}");` 코드가 에러인 이유는 무엇입니까?
> 4.  `"hello"`의 타입은 무엇입니까?
> 5.  `fn count(text: &str)` 시그니처가 `fn count(text: &String)` 시그니처보다 나은 이유는
>     무엇입니까?
> 6.  *[4](04-ownership.md)장에서:* `a`가 `String`일 때, `let b = a;` 뒤에 `a`를 출력할 수 없는
>     이유는 무엇입니까?
> 7.  *[3](03-functions-and-control-flow.md)장에서:* 마지막 줄이 `x + 1;`인 함수는 무엇을
>     반환합니까?
>
> [정답은 책 끝에 있습니다.](answers.md#answers-05-borrowing)

> **정리.**
>
> - `&x` 표현식은 소유하지 않고 빌립니다. `&mut x` 표현식은 바꿀 권한까지 가지고 빌립니다.
> - 읽는 쪽이 여럿이거나 쓰는 쪽이 하나이며, 둘 다는 안 됩니다. 빌림은 마지막으로 사용될 때까지
>   이어집니다.
> - 참조자는 자신이 가리키는 값보다 오래 살 수 없습니다.
> - 슬라이스(`&str`, `&[T]`)는 연속된 데이터를 들여다보는, 빌린 창입니다.
> - **기억할 그림:** 모든 변수에는 권한(읽기, 쓰기, 소유)이 있고, 빌림은 끝날 때까지 그중 일부를
>   가져갑니다.
