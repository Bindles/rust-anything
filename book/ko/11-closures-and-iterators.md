<!-- i18n: source=73d54996 status=draft -->

# 클로저와 반복자

<div class="lede">

카운터를 쓰는 반복문과 `if`로도 충분히 되고, 많은 Rust 프로그래머는 더 짧은 방식을 좋아합니다.
목록에 무슨 일이 일어나야 하는지를 단계별로 적어 두고, 반복은 Rust에게 맡기는 방식입니다. 이
방식에는 두 가지 발상이 쓰입니다. 클로저(closure)라고 부르는 이름 없는 작은 함수와,
반복자(iterator)입니다.

</div>

> **배울 내용.**
>
> - 클로저가 무엇이고, 주변의 변수를 어떻게 쓸 수 있는지.
> - 반복자가 무엇이고, `map`, `filter`, `sum`, `collect`가 어떻게 맞물리는지.
> - 반복자 코드가 왜 게으른지(lazy).
> - `iter()`, `iter_mut()`, `into_iter()`는 어떻게 다른지.

## 클로저

**클로저**는 다른 코드 한가운데에 이름 없이 쓰는 작은 함수입니다. 매개변수는 세로 막대 `| |` 사이에
쓰고, 그 뒤에 본문이 옵니다.

**src/main.rs**

``` rust
fn main() {
    let add = |a, b| a + b;
    let double = |x: i32| x * 2;

    println!("{}", add(2, 3));
    println!("{}", double(21));
}
```

**출력**

``` text
5
42
```

타입은 생략해도 됩니다. Rust가 클로저를 쓰는 방식을 보고 알아내기 때문입니다. 여러 줄이 필요하면
함수처럼 중괄호를 씁니다.

클로저는 **주변의 변수를 쓸 수도** 있습니다. 보통의 함수는 그럴 수 없습니다.

**src/main.rs**

``` rust
fn main() {
    let factor = 3;
    let times_factor = |x: i32| x * factor;

    println!("{}", times_factor(5));
    println!("{}", times_factor(10));
}
```

**출력**

``` text
15
30
```

클로저는 `factor`를 빌려서 *캡처*합니다. 그래서 평소의 규칙이 그대로 적용됩니다. 클로저가 존재하는
동안에는 `factor`를 바꿀 수 없습니다. 클로저가 소유권을 가져가게 하려면 막대 앞에 `move`라는 단어를
붙입니다. 이것은 대부분 스레드를 시작할 때 필요하므로 나중으로 미룹니다.

클로저는 대개 내 쪽에서 약간의 동작을 받아야 하는 다른 함수에 넘겨집니다. 가장 잘 알려진 예가 다음
절의 반복자 메서드입니다.

## 반복자

**반복자**는 항목을 한 번에 하나씩 내주는 것입니다. 이미 `for x in &v`에서 하나를 쓰고 있습니다.
`for` 반복문은 항목이 다 떨어질 때까지 반복자에게 다음 항목을 달라고 요청합니다.

반복자에는 유용한 메서드가 많습니다. 다음은 Rust에서 가장 흔한 패턴인 *파이프라인*(pipeline)입니다.
항목을 가지고 시작해서, 단계마다 바꾸고, 결과를 모읍니다(그림 15).

<figure>
<img src="figures/iterator.svg"
alt="그림 15. 반복자 파이프라인. 각 단계는 작은 일 하나만 합니다. collect가 결과를 요청하기 전까지는 아무것도 실행되지 않습니다." />
<figcaption aria-hidden="true"><strong>그림 15.</strong> 반복자 파이프라인. 각 단계는 작은 일 하나만
합니다. collect가 결과를 요청하기 전까지는 아무것도 실행되지 않습니다.</figcaption>
</figure>

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    let result: Vec<i32> = numbers
        .iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * 10)
        .collect();

    println!("{:?}", result);
}
```

**출력**

``` text
[20, 40, 60]
```

위에서부터 한 문장처럼 읽어 보세요. *숫자를 가져와서, 짝수만 남기고, 각각에 10을 곱하고, 목록으로
모읍니다.*

- `.iter()` 메서드는 각 항목을 **빌리는** 반복자를 시작합니다(그래서 각 `n`은 `&i32`입니다).
- `.filter(|n| ...)` 메서드는 클로저가 `true`를 반환하는 항목만 남깁니다. 여기서 `n`은
  `&&i32`입니다. `*n` 표현식은 `&` 하나를 벗기고, Rust는 `&i32`도 `%` 연산자와 함께 쓸 수 있습니다.
  순수한 숫자를 얻으려면 다음 예제처럼 `**n` 형태로 씁니다.
- `.map(|n| n * 10)` 메서드는 각 항목을 다른 무언가로 바꿉니다.
- `.collect()` 메서드는 결과를 새 컬렉션으로 모읍니다. 타입 어노테이션 `Vec<i32>` 표기가 어떤
  종류인지 알려 줍니다.

늘 쓰게 될 다른 메서드들입니다.

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![4, 8, 15, 16, 23, 42];

    let total: i32 = numbers.iter().sum();
    let how_many = numbers.iter().filter(|n| **n > 10).count();
    let first_big = numbers.iter().find(|n| **n > 10);
    let any_odd = numbers.iter().any(|n| n % 2 == 1);
    let all_pos = numbers.iter().all(|n| *n > 0);

    println!("total = {total}");
    println!("over ten: {how_many}");
    println!("first over ten: {:?}", first_big);
    println!("any odd? {any_odd}, all positive? {all_pos}");

    for (i, n) in numbers.iter().enumerate().take(2) {
        println!("item {i} is {n}");
    }

    let names = ["Ada", "Grace"];
    let ages = [36, 45];
    for (name, age) in names.iter().zip(ages.iter()) {
        println!("{name} is {age}");
    }
}
```

**출력**

``` text
total = 108
over ten: 4
first over ten: Some(15)
any odd? true, all positive? true
item 0 is 4
item 1 is 8
Ada is 36
Grace is 45
```

`sum`은 모두 더합니다. `count`는 개수를 셉니다. `find`는 처음으로 일치하는 항목을 주는데, 일치하는
것이 없을 수도 있으므로 `Option`으로 줍니다. `any`와 `all`은 예, 아니요로 답하는 질문에 답합니다.
`enumerate`는 각 항목에 그 위치를 짝지어 주고, `zip`은 두 목록을 나란히 따라갑니다. `take(2)` 호출은
두 항목 뒤에 멈춥니다.

### 반복자는 게으릅니다

`map`이나 `filter` 같은 메서드는 호출해도 아무 일도 하지 않습니다. *계획*만 세웁니다. 일은
`collect`, `sum`, `for` 반복문처럼 무언가가 결과를 요청할 때에야 일어납니다.

> **먼저 예측해 보세요.**
>
> 이 프로그램은 안에 `println!` 매크로가 들어 있는 반복자를 만들고, “before collect”를 출력한 다음,
> 값을 모읍니다. 줄은 어떤 순서로 나타날까요?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    let it = v.iter().map(|x| {
        println!("visiting {x}");
        x * 2
    });
    println!("before collect");
    let out: Vec<i32> = it.collect();
    println!("{:?}", out);
}
```

**출력**

``` text
before collect
visiting 1
visiting 2
visiting 3
[2, 4, 6]
```

`collect` 전에는 아무 항목도 방문하지 않았습니다. 게으름은 좋은 것입니다. 파이프라인은 데이터를 한
번만 훑고 단계 사이에 임시 목록을 만들지 않으므로, 릴리스 빌드에서는 대개 손으로 쓴 반복문과 거의
같은 속도로 실행됩니다.

## 반복자를 시작하는 세 가지 방법

반복자가 항목을 어떻게 다루는지는 소유권에서 중요합니다. 흔한 시작 방법은 세 가지입니다.

| 메서드                        | 받는 것                       | 그 뒤의 목록   |
|-------------------------------|-------------------------------|----------------|
| `.iter()`                     | `&T`: 각 항목의 빌림          | 그대로 내 것   |
| `.iter_mut()`                 | `&mut T`: 각 항목의 가변 빌림 | 그대로 내 것   |
| 소유한 `Vec`에 `.into_iter()` | `T`: 항목 자체                | **다 써 버림** |

(`for x in &v`처럼 *빌린* 목록에 `.into_iter()` 메서드를 쓰면 `&T` 타입을 주고 목록은 건드리지
않습니다.) 다른 이유가 없다면 `.iter()` 메서드를 쓰세요. `into_iter()` 메서드는 항목을 꺼내고 싶을
때, 예를 들어 `String`을 새 목록으로 옮기고 싶을 때 씁니다. 그 뒤에 옛 목록은 사라지는데,
[4](04-ownership.md)장에서 배운 것과 같은 이동입니다.

**src/main.rs**

``` rust
fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
    println!("{:?}", upper);
    println!("{:?}", names);
}
```

**컴파일러의 메시지**

``` text
error[E0382]: borrow of moved value: `names`
 --> src/main.rs:5:22
  |
2 |     let names = vec![String::from("Ada"), String::from("Grace")];
  |         ----- move occurs because `names` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
  |                                    ----------- `names` moved due to this method call
4 |     println!("{:?}", upper);
5 |     println!("{:?}", names);
  |                      ^^^^^ value borrowed here after move
```

컴파일러는 *moved due to this method call*(이 메서드 호출 때문에 이동됨)이라는 메모로 범인까지 짚어
줍니다. 고치는 방법은 `.iter()` 메서드와 `.map(|n| n.to_uppercase())` 메서드를 쓰는 것입니다. 이러면
각 이름을 빌리기만 합니다.

## 클로저로 정렬하기

정렬은 클로저를 쓰기에 좋은 자리입니다.

**src/main.rs**

``` rust
fn main() {
    let mut words = vec!["pear", "fig", "banana", "kiwi"];

    words.sort();
    println!("{:?}", words);

    words.sort_by_key(|w| w.len());
    println!("{:?}", words);

    words.sort_by(|a, b| b.cmp(a));
    println!("{:?}", words);
}
```

**출력**

``` text
["banana", "fig", "kiwi", "pear"]
["fig", "kiwi", "pear", "banana"]
["pear", "kiwi", "fig", "banana"]
```

`sort_by_key`는 클로저가 계산한 값을 기준으로 정렬합니다. 키가 같은 항목은 원래 순서를
유지합니다(그래서 `kiwi`가 `pear`보다 앞에 남습니다). `sort_by`는 비교할 두 항목을 주고, `b.cmp(a)`
호출은 순서를 뒤집습니다.

> **다른 언어에서 오신 분께.**
>
> - **Python:** `filter(...).map(...)` 조합은 제너레이터 파이프라인이나 목록 컴프리헨션과
>   비슷합니다. `[n * 10 for n in numbers if n % 2 == 0]` 같은 코드입니다.
> - **JavaScript:** `.iter().filter().map().collect()` 체인은 `array.filter().map()`에 해당합니다.
>   차이는, Rust에서는 게으르고 임시 배열을 만들지 않는다는 것입니다.
> - **Java:** `Stream` API에 해당합니다. **C#:** LINQ에 해당합니다. **C++:** 레인지에 해당합니다.

## 줄을 올바른 순서로

> **줄을 올바른 순서로.**
>
> 이 프로그램은 각 숫자를 제곱하고 합계를 출력합니다. 줄을 올바른 순서로 놓아 보세요.
>
> ``` text
>     println!("{total}");
>         .map(|n| n * n)
> fn main() {
>     let total: i32 = numbers
>     let numbers = vec![1, 2, 3];
>         .iter()
> }
>         .sum();
> ```

## 직접 해 보기

> **직접 해 보기.**
>
> 1.  첫 번째 파이프라인의 필터를 3보다 큰 숫자만 남기도록 바꿔 보세요.
> 2.  `.map(|w| w.len())` 호출로, 단어 목록을 그 단어들의 길이 목록으로 바꿔 보세요.
> 3.  목록에 `.iter().max()` 메서드와 `.iter().min()` 메서드를 써 보세요. 어떤 타입을 반환합니까? 왜
>     그렇습니까?
> 4.  앞 장에서 쓴 `for` 반복문 하나를 반복자 파이프라인으로 다시 써 보세요.

## 만들어 보기

> **만들어 보기.**
>
> `let text = "the quick brown fox jumps over the lazy dog";` 구문으로 `text`를 정의했을 때, 다음을
> 출력하는 프로그램을 작성해 보세요.
>
> 1.  글자가 3개보다 많은 단어는 몇 개인지,
> 2.  `.split_whitespace().max_by_key(|w| w.len())` 체인을 써서 가장 긴 단어,
> 3.  단어를 대문자로 바꾼 `Vec<String>`.

## 스스로 확인

> **스스로 확인.**
>
> 1.  `|a, b| a + b` 클로저는 무슨 뜻입니까?
> 2.  함수는 못 하는데, 클로저는 왜 바깥에서 정의한 변수를 쓸 수 있습니까?
> 3.  반복자에서 *게으르다*는 무슨 뜻입니까? 일은 언제 일어납니까?
> 4.  `Vec<String>`에서 `.iter()` 메서드와 `.into_iter()` 메서드는 어떻게 다릅니까?
> 5.  `.collect()` 메서드는 무엇을 알아야 하고, 어떻게 알려 줍니까?
> 6.  *[9](09-errors.md)장에서:* `?` 연산자는 `Err`에서 무엇을 합니까?
> 7.  *[8](08-collections.md)장에서:* `get`은 무엇을 반환합니까?
>
> [정답은 책 끝에 있습니다.](answers.md#answers-11-closures-and-iterators)

> **정리.**
>
> - 클로저는 이름 없는 작은 함수입니다: `|x| x * 2`. 주변의 변수를 쓸 수 있습니다.
> - 반복자 파이프라인은 `.iter()` 메서드로 시작하고, `map`과 `filter`로 항목을 바꾸고, `collect`나
>   `sum` 같은 것으로 끝납니다.
> - 반복자는 게으릅니다. 한 번만 훑고, 임시 목록이 없고, 릴리스 빌드에서는 대개 손으로 쓴 반복문만큼
>   빠릅니다.
> - `.iter()` 메서드는 빌리고, `.iter_mut()` 메서드는 가변으로 빌리고, `.into_iter()` 메서드는
>   항목을 가져가고 목록을 다 써 버립니다.
