<!-- i18n: source=a09ed981 status=draft -->

# 컬렉션: Vec, String, HashMap

<div class="lede">

배열은 크기가 고정되어 있습니다. 실제 프로그램에는 늘어나는 목록, 바뀌는 텍스트, 이름으로 찾아보기가
필요합니다. 표준 라이브러리는 이를 위해 세 가지 *컬렉션*(collection)을 제공하며, 초보자에게 필요한
것의 대부분을 다룹니다.

</div>

> **배울 내용.**
>
> - 늘어나는 목록인 `Vec<T>` 타입을 사용하는 방법.
> - `String`이 실제로 어떻게 동작하는지, 그리고 왜 숫자로 인덱스를 매길 수 없는지.
> - `HashMap<K, V>` 타입으로 키(key)를 이용해 값을 찾는 방법.
> - 컬렉션 안의 값에 소유권(ownership)과 빌림(borrowing)이 어떻게 적용되는지.

## Vec: 늘어나는 목록

`Vec<T>` 타입(“벡터”라고 읽습니다)은 한 타입 `T`의 값을 원하는 만큼, 차례로 담습니다. 값은
힙(heap)에 있으므로 프로그램이 실행되는 동안 목록이 늘어날 수 있습니다.

**src/main.rs**

``` rust
fn main() {
    let mut scores: Vec<u32> = Vec::new();
    scores.push(90);
    scores.push(75);
    scores.push(82);

    let more = vec![60, 99];

    println!("{:?}", scores);
    println!("first = {}, count = {}", scores[0], scores.len());
    println!("{:?}", more);
}
```

**출력**

``` text
[90, 75, 82]
first = 90, count = 3
[60, 99]
```

`Vec::new()` 함수는 빈 목록을 만들고, `push` 메서드는 끝에 항목을 추가합니다. `vec![...]` 매크로는
시작 값이 있는 목록을 만듭니다. 항목은 `scores[0]`처럼 읽으며, 번호는 0부터 셉니다.

### 인덱스가 잘못되었을 때

> **먼저 예측해 보세요.**
>
> 목록에 항목이 세 개뿐인데 `v[99]`처럼 없는 항목을 요청하면 어떻게 될까요?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    println!("{}", v[99]);
}
```

**프로그램의 메시지**

``` text
index out of bounds: the len is 3 but the index is 99
```

프로그램이 *패닉*(panic)으로 멈춥니다. 안전하게 실패하는 방법입니다. C에서처럼 내 것이 아닌 메모리를
읽는 대신, 메시지를 남기고 프로그램을 끝냅니다. 항목이 없는 것이 버그가 아니라 정상적인 상황이라면
`Option`을 반환하는 `get`을 쓰세요:

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];

    match v.get(99) {
        Some(n) => println!("found {n}"),
        None => println!("no item at 99"),
    }

    println!("{:?}", v.get(1));
}
```

**출력**

``` text
no item at 99
Some(2)
```

### Vec 순회하기

`for`를 씁니다. 읽으려면 `&` 기호로, 각 항목을 바꾸려면 `&mut` 참조자로 목록을 빌립니다. 빌림 없이
`for x in v` 코드를 쓰면, `for`는 순회하는 대상을 이동시키므로 반복문이 목록을 **가져갑니다**.

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];

    for x in &v {
        println!("read {x}");
    }

    for x in &mut v {
        *x *= 10;
    }

    println!("{:?}", v);
}
```

**출력**

``` text
read 1
read 2
read 3
[10, 20, 30]
```

두 번째 반복문에서 `x`는 `&mut i32`, 곧 항목에 대한 참조자입니다. `*x *= 10` 코드의 `*` 기호는
“`x`가 가리키는 대상”을 뜻합니다. 숫자 자체를 바꾸려면 이 기호가 필요합니다.

여기서도 [5](05-borrowing.md)장의 규칙을 만났습니다. 반복문이 `v`를 읽는 동안에는 `v`에 `push`
메서드를 호출할 수 없습니다. 반복문이 `&` 참조자를 쥐고 있으므로 쓰는 쪽은 기다려야 합니다.

### Vec이 늘어나는 방식

`Vec`은 여분의 공간을 두기 때문에 대부분의 `push`에는 새 메모리가 필요하지 않습니다.
*길이*(length)는 `Vec`이 담고 있는 항목의 수이고, *용량*(capacity)은 담을 공간이 있는 항목의
수입니다. 가득 차면 더 큰 블록, 보통 두 배 크기의 블록을 요청하고 항목을 그곳으로 옮깁니다. 실제로
측정해 보았습니다(그림 13). 이것을 직접 관리할 필요는 없습니다. 하지만 [5](05-borrowing.md)장의
`push`가 왜 참조자를 무효로 만들 수 있는지 설명해 주므로 알아 둘 만합니다.

**src/main.rs**

``` rust
fn main() {
    let mut v: Vec<i32> = Vec::new();
    let mut last = usize::MAX;
    for i in 0..=100 {
        if v.capacity() != last {
            println!("capacity {} at length {}", v.capacity(), v.len());
            last = v.capacity();
        }
        v.push(i);
    }
}
```

**출력**

``` text
capacity 0 at length 0
capacity 4 at length 1
capacity 8 at length 5
capacity 16 at length 9
capacity 32 at length 17
capacity 64 at length 33
capacity 128 at length 65
```

<figure>
<img src="figures/vec-capacity.svg"
alt="그림 13. 100개의 값을 push할 때 Vec&lt;i32&gt;의 용량. 정확한 숫자는 구현 세부 사항이며 다른 버전의 Rust에서는 바뀔 수 있습니다." />
<figcaption aria-hidden="true"><strong>그림 13.</strong> 100개의 값을 <code>push</code>할 때
<code>Vec&lt;i32&gt;</code>의 용량. 정확한 숫자는 구현 세부 사항이며 다른 버전의 Rust에서는 바뀔 수
있습니다.</figcaption>
</figure>

## String: 늘어나는 텍스트

`String`은 올바른 텍스트임이 보장된 바이트의 `Vec`입니다. 그래서 둘은 비슷하게 동작합니다. 문자열을
만들고, 덧붙이고, 이어 붙입니다:

**src/main.rs**

``` rust
fn main() {
    let mut s = String::new();
    s.push_str("hello");
    s.push(' ');
    s.push_str("world");
    println!("{s}");

    let a = String::from("tic");
    let b = String::from("tac");
    let joined = a + "-" + &b;
    println!("{joined}");

    let name = "Ada";
    let msg = format!("{name} wrote {} programs", 3);
    println!("{msg}");
}
```

**출력**

``` text
hello world
tic-tac
Ada wrote 3 programs
```

`a + "-" + &b` 식을 보세요. `+` 연산자는 `a`를 값으로 가져가므로 `a`는 이동되어 다시 쓸 수 없습니다.
오른쪽은 빌린 텍스트입니다. `format!` 매크로는 쉬운 방법입니다. `println!`처럼 동작하지만 새
`String`을 돌려주고, 아무것도 이동시키지 않습니다.

### String에 인덱스를 쓸 수 없는 이유

다른 언어에서 `s[0]`처럼 써 본 적이 있을 것입니다. Rust는 허락하지 않습니다.

**src/main.rs**

``` rust
fn main() {
    let s = String::from("hello");
    let c = s[0];
    println!("{c}");
}
```

**컴파일러의 메시지**

``` text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:15
  |
3 |     let c = s[0];
  |               ^ string indices are ranges of `usize`
```

이유는 유니코드입니다. 텍스트는 UTF-8로 저장되는데, 여기서는 문자 하나가 1바이트에서 4바이트까지
차지할 수 있습니다. 0번 바이트는 문자의 절반일 수도 있습니다. `"héllo"`의 바이트 수와 문자 수를 세어
보세요:

**src/main.rs**

``` rust
fn main() {
    let s = "héllo";
    println!("bytes = {}, chars = {}", s.len(), s.chars().count());

    for c in "añb".chars() {
        println!("{c}");
    }
}
```

**출력**

``` text
bytes = 6, chars = 5
a
ñ
b
```

`len()` 메서드는 **바이트**를 셉니다. `é`는 2바이트를 차지합니다. 문자를 하나씩 훑으려면 `.chars()`
메서드를 쓰고(악센트가 있는 글자를 두 부분으로 쓴 경우는 두 문자로 셉니다), 범위로
슬라이스(`&s[0..2]`)하는 것은 바이트 위치를 확신할 때만 하세요. 문자를 반으로 가르는 슬라이스는
패닉에 빠집니다. 여기서 엄격하게 구는 덕분에 텍스트 버그의 한 종류가 통째로 사라집니다.

## HashMap: 키로 찾아보기

`HashMap<K, V>` 타입은 쌍을 저장합니다. `K` 타입의 키와 `V` 타입의 값입니다. 키로 값을 요청하면
빠르게 찾아 줍니다. 다른 언어에서 딕셔너리, 맵, 객체라고 부르는 것입니다.

프렐루드(prelude)에 들어 있지 않으므로 `use`로 가져와야 합니다:

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let mut ages = HashMap::new();
    ages.insert(String::from("Ada"), 36);
    ages.insert(String::from("Grace"), 45);

    println!("{:?}", ages.get("Ada"));
    println!("{:?}", ages.get("Linus"));
    println!("{}", ages.len());

    ages.insert(String::from("Ada"), 37);
    println!("{:?}", ages.get("Ada"));
}
```

**출력**

``` text
Some(36)
None
2
Some(37)
```

`get`은 `Option`을 반환합니다. 키가 없을 수도 있기 때문입니다. 이미 있는 키를 삽입하면 그 값이
교체됩니다. 여기서 키는 소유한 `String` 값이므로 `insert`가 그것을 가져갑니다. 맵이 소유자가 됩니다.

### entry로 세기

“이 키의 횟수에 1을 더하고, 새 키라면 0에서 시작한다”는 작업은 아주 흔합니다. `entry` 메서드는
이것을 한 줄로 해 줍니다:

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let text = "the cat and the hat and the bat";
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    for (word, n) in words {
        println!("{word}: {n}");
    }
}
```

**출력**

``` text
and: 2
bat: 1
cat: 1
hat: 1
the: 3
```

핵심 줄을 조각으로 나눠 읽어 보세요. `counts.entry(word)` 부분은 키를 찾습니다. `.or_insert(0)`
부분은 키가 새것이면 `0` 값을 넣고, 어느 쪽이든 그 값에 대한 가변 참조자를 돌려줍니다. 그다음 `*`
기호와 `+= 1` 부분이 1을 더합니다.

> **주의.**
>
> `HashMap`은 **정해진 순서가 없습니다**. 반복문으로 돌며 출력하면 실행할 때마다 순서가 다를 수
> 있습니다. 순서가 중요할 때는 예제처럼 항목을 `Vec`에 모아 먼저 정렬하세요.

> **다른 언어에서 오신 분께.**
>
> - **Python:** `Vec`은 `list`이고 `HashMap`은 `dict`입니다. Python의 `dict`는 삽입 순서를
>   기억하지만 Rust의 `HashMap`은 그렇지 않습니다. 정렬한 `Vec`은 `sorted(d.items())` 호출과
>   비슷합니다.
> - **JavaScript:** `Vec`은 `Array`이고 `HashMap`은 `Map`입니다. Rust의 목록은 한 가지 타입만
>   담습니다.
> - **Java와 C#:** `Vec<T>`는 `ArrayList<T>`/`List<T>`에 해당하고, `HashMap<K, V>`는
>   `HashMap`/`Dictionary`에 해당합니다.

## 줄을 올바른 순서로

> **줄을 올바른 순서로.**
>
> 이 프로그램은 목록에서 50보다 큰 점수만 남기고 그 개수를 출력합니다. 줄을 올바른 순서로 놓아
> 보세요.
>
> ``` text
>     }
>         }
>     println!("{}", passed.len());
>     let mut passed = Vec::new();
> }
> fn main() {
>         if s > 50 {
>             passed.push(s);
>     for s in [30, 80, 55, 10] {
> ```

## 직접 해 보기

> **직접 해 보기.**
>
> 1.  `scores`의 마지막 항목을 꺼내는 `let last = scores.pop();` 줄을 추가해 보세요. `last`의 타입은
>     무엇입니까?
> 2.  세기 예제에서 단어의 수 대신 단어에 들어 있는 **글자**를 세어 보세요. `.chars()` 메서드를
>     쓰세요.
> 3.  `String`에 `let c = s.chars().nth(0);` 코드를 써 보세요. 무엇을 반환합니까?
> 4.  `for x in &v` 반복문 안에 `v.push(4)` 호출을 넣고 에러를 읽어 보세요.

## 만들어 보기

> **만들어 보기.**
>
> 이름과 전화번호의 맵을 저장하고, 항목 세 개를 추가한 다음, 이름 두 개를 찾아보는 프로그램을
> 작성하세요. 하나는 있는 이름이고 하나는 없는 이름입니다. 없는 이름에는 `match`를 사용해
> `not found` 문구를 출력하세요.
>
> 확장 과제: 가장 긴 단어를 반환하고, 목록이 비어 있으면 `None`을 반환하는
> `fn longest(words: &[String]) -> Option<&String>` 함수를 작성하세요.

## 스스로 확인

> **스스로 확인.**
>
> 1.  `Vec::get(i)` 메서드는 무엇을 반환하며, `v[i]`와는 어떻게 다릅니까?
> 2.  `for x in v` 코드는 왜 반복문 뒤에 `v`를 쓰지 못하게 하며, `v`를 계속 쓰려면 무엇을 써야
>     합니까?
> 3.  Rust는 왜 `my_string[0]` 식을 허용하지 않습니까?
> 4.  `*counts.entry(word).or_insert(0) += 1;` 구문은 무슨 일을 합니까?
> 5.  `HashMap`을 출력하기 전에 왜 정렬해야 합니까?
> 6.  *[7](07-enums-and-match.md)장에서:* `Option<T>`의 두 열거자는 무엇입니까?
> 7.  *[5](05-borrowing.md)장에서:* `Vec`의 항목 하나에 대한 참조자를 쥐고 있는 동안 왜 `Vec`에
>     `push`할 수 없습니까?
>
> [정답은 책 끝에 있습니다.](answers.md#answers-08-collections)

> **정리.**
>
> - `Vec<T>` 타입은 늘어나는 목록입니다. 항목이 없는 것이 정상일 때는 `get`을 쓰세요.
> - `String`은 UTF-8로 저장되는, 늘어나는 텍스트입니다. 숫자로 인덱스를 매길 수는 없지만 `chars()`로
>   훑을 수 있습니다.
> - `HashMap<K, V>` 타입은 키로 값을 찾습니다. `entry(...).or_insert(...)` 조합은 세거나 묶을 때
>   쓰는 방법입니다.
> - 컬렉션은 항목을 소유합니다. 항목을 가져가지 않고 읽거나 바꾸려면 빌리세요(`&`, `&mut`).
