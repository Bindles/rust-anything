<!-- i18n: source=611137c1 status=draft -->

# الوحدات والصناديق والاختبارات

<div class="lede">

البرنامج المكوَّن من ملف واحد تتجمع فيه خمسون دالة يصعب قراءته. يبيّن هذا الفصل كيف تقسّم الشيفرة إلى
وحدات وملفات، وكيف تستخدم مكتبات كتبها غيرك، وكيف تكتب اختبارات تتيح لك تغيير الشيفرة دون خوف.

</div>

> **ما الذي ستتعلمه.**
>
> - كيف تنظّم `mod` و `pub` و `use` الشيفرة.
> - كيف تقسّم برنامجًا إلى عدة ملفات.
> - كيف تضيف مكتبة (أي *صندوقًا* (crate)) بالأمر `cargo add`.
> - كيف تكتب الاختبارات وتشغّلها بالأمر `cargo test`.

## كلمات ستسمعها

- **الحزمة** (package) هي ما ينشئه `cargo new`: مجلد فيه ملف `Cargo.toml`.
- **الصندوق** (crate) وحدة بناء واحدة: إما برنامج (*صندوق تنفيذي*، binary crate، يبدأ من
  `src/main.rs`) وإما مكتبة (*صندوق مكتبة*، library crate، يبدأ من `src/lib.rs`). وتضم الحزمة صندوقًا
  واحدًا أو أكثر.
- **الوحدة** (module) مجموعة مسمّاة من الشيفرة داخل الصندوق.

## الوحدات

تجمع الوحدة العناصر المتصلة ببعضها، وتحدد أيها يظهر من الخارج. تكتب الوحدة بالكلمة `mod`:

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

**المخرجات**

``` text
planted beans
carrot
```

تشكّل الوحدات شجرة (الشكل 16). وتتنقل فيها بالعلامة `::`، كما تتنقل بين المجلدات في مسار.

<figure>
<img src="figures/module-tree.svg"
alt="الشكل 16. الصندوق شجرة من الوحدات. الصندوق نفسه هو الجذر. ومسار مثل crate::kitchen::cook يسمّي دالة بالنزول في الشجرة." />
<figcaption aria-hidden="true"><strong>الشكل 16.</strong> الصندوق شجرة من الوحدات. الصندوق نفسه هو
الجذر. ومسار مثل crate::kitchen::cook يسمّي دالة بالنزول في الشجرة.</figcaption>
</figure>

### العناصر خاصة افتراضيًا

> **توقّع أولًا.**
>
> كُتبت `plant` بدون `pub`. و `main` خارج الوحدة `garden` وتستدعيها. هل ستُترجم الشيفرة؟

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

**ما يقوله المترجم**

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

العناصر داخل الوحدة خاصة: لا تستطيع الشيفرة الخارجية الوصول إليها. أضف `pub` لتشاركها. وهذا خيار
افتراضي جيد. فيمكن للوحدة أن تُخفي دوالّها المساعدة، وتُظهر لبقية البرنامج مجموعة صغيرة مرتبة من الدوال
فقط.

### أسماء أقصر مع use

كتابة المسارات الطويلة متعبة. تُدخل `use` اسمًا إلى النطاق:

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

**المخرجات**

``` text
27
16
```

لقد استخدمت `use` من قبل مع `std::collections::HashMap`. وداخل الوحدة تعني `super::` «الوحدة التي
فوقي»، وتعني `crate::` «جذر هذا الصندوق».

## التقسيم إلى ملفات

عندما تكبر الوحدة، أعطها ملفها الخاص. ضع الشيفرة في `src/garden.rs`، واكتب في `src/main.rs` السطر
`mod garden;` بفاصلة منقوطة بدل الأقواس المعقوفة. فتحمّل Rust الملف عنك.

``` text
my_project/
├── Cargo.toml
└── src/
    ├── main.rs      فيه السطر  mod garden;
    └── garden.rs    فيه شيفرة الوحدة garden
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

الشيفرة هي نفسها تمامًا التي كانت داخل `mod garden { ... }`، وقد نُقلت فقط. صارت الأقواس المعقوفة هي
الملف، ولا تزال `garden::plant` تعمل.

## استخدام مكتبة

تُسمّى مكتبات Rust صناديق، وهي مشتركة على الموقع [crates.io](https://crates.io). تضيف واحدًا بالأمر
`cargo add`. وكمثال، لنأخذ `itertools`، وهي مكتبة فيها طرق إضافية للمكرِّرات.

**الطرفية**

``` bash
cargo new greeter
cd greeter
cargo add itertools
```

يعدّل Cargo الملف `Cargo.toml` عنك:

**Cargo.toml**

``` toml
[dependencies]
itertools = "0.15.0"
```

قد يكون رقم الإصدار أحدث حين تقرأ هذا، ولا بأس بذلك. والآن استخدمها في `src/main.rs`:

**src/main.rs**

``` rust
use itertools::Itertools;

fn main() {
    let numbers = [1, 2, 3];
    println!("{}", numbers.iter().join(", "));
}
```

**الطرفية**

``` bash
cargo run
```

**المخرجات**

``` text
   Compiling either v1.19.0
   Compiling itertools v0.15.0
   Compiling greeter v0.1.0 (/home/you/greeter)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.76s
     Running `target/debug/greeter`
1, 2, 3
```

نزّل Cargo الصندوق والصندوق الذي يعتمد عليه، وترجمهما، وشغّل برنامجك. يستغرق البناء الأول وقتًا أطول،
وتعيد البناءات اللاحقة استخدام ما أُنجز. كما كتب Cargo ملفًا اسمه `Cargo.lock` يسجّل الإصدارات الدقيقة
التي استخدمها، ليكون بناؤك غدًا هو نفسه اليوم.

> **انتبه.**
>
> الصندوق شيفرة كتبها شخص آخر، وتعمل بالصلاحيات نفسها التي تعمل بها شيفرتك. فضّل الصناديق الواسعة
> الاستخدام والمصانة، واقرأ توثيقها على [docs.rs](https://docs.rs)، وأبقِ قائمة اعتمادياتك قصيرة.

## الاختبارات

الاختبار دالة تتحقق من أن شيفرة أخرى تعمل. في Rust اختبارات مدمجة، بلا مكتبة إضافية. تعلّم الدالة
بالوسم `#[test]`، وتستخدم `assert_eq!(left, right)` للمقارنة. ينجح الاختبار إذا انتهى، ويفشل إذا
توقف طارئًا (panic).

من المعتاد وضع الاختبارات في وحدة أسفل الملف نفسه، موسومة بـ `#[cfg(test)]` حتى لا تُبنى إلا عند
الاختبار:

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

تُدخل `use super::*;` كل ما في الوحدة التي فوقها إلى الاختبارات. شغّلها بالأمر:

**الطرفية**

``` bash
cargo test
```

**المخرجات**

``` text
running 2 tests
test tests::adds_two_numbers ... ok
test tests::adds_negative_numbers ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

(يطبع `cargo test` أسطرًا أخرى قليلة عن الترجمة وعن أماكن الاختبارات. وهذه هي الأسطر المهمة.) والآن
اكسر أحدها عمدًا. غيّر القيمة المتوقعة في الاختبار الثاني إلى `-6`:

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

**ما يقوله المترجم**

``` text
test tests::adds_negative_numbers ... FAILED
assertion `left == right` failed
left: -5
right: -6
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

رسالة الفشل الجيدة تقول لك اسم الاختبار، وأي سطر، والقيمتين معًا. لاحظ أن اختبارًا واحدًا فاشلًا لا يوقف
بقية الاختبارات. أصلح الرقم وشغّل من جديد، فيعود السطر أخضر.

> **نصيحة.**
>
> اكتب اختبارًا كلما وجدت علّة: اكتب أولًا اختبارًا يفشل بسبب العلّة، ثم أصلح الشيفرة حتى ينجح. فلا
> تستطيع العلّة أن تعود في صمت. وأكبر مثال على ذلك في هذا الكتاب هو [الفصل
> 13](13-project-wordfreq.md)، حيث تمنحنا الاختبارات الثقة لتغيير الشيفرة.

ويمكنك أيضًا أن تختبر أن شيئًا ما يسير على نحو خاطئ، بالوسم `#[should_panic]`، ويمكن للاختبارات أن
تعيد `Result` لتستخدم `?` داخلها. أما الآن فتكفي `assert_eq!` و `assert!` لمعظم الحاجات.

> **قادم من لغة أخرى؟.**
>
> - **JavaScript:** `cargo test` يشبه Jest أو Vitest، لكنه مدمج. **Python:** يشبه `pytest`،
>   والاختبار بجوار الشيفرة.
> - **Java:** `mod tests` تشبه صنف JUnit في الملف نفسه. **Go:** الفكرة نفسها كما في `go test`.
> - **npm وpip وMaven:** الملف `Cargo.toml` هو `package.json`، والملف `Cargo.lock` هو
>   `package-lock.json`.

## رتّب الأسطر

> **رتّب الأسطر.**
>
> في هذا البرنامج وحدة فيها دالة معلَنة بـ `pub`، تستدعيها `main` عبر `use`. رتّب الأسطر.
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

## جرّبه

> **جرّبه.**
>
> 1.  احذف `pub` من `garden::vegetables` واقرأ الخطأ.
> 2.  أضف اختبارًا بالوسم `#[test]` للدالة `cube` (داخل مثال الوحدة)، وشغّل `cargo test`.
> 3.  شغّل `cargo add fastrand` في مشروع جديد وانظر ماذا تغيّر في `Cargo.toml`.
> 4.  اكتب اختبارًا تتوقع أن يفشل، واقرأ رسالة الفشل كاملة.

## اصنعه

> **اصنعه.**
>
> أنشئ مشروعًا فيه وحدة `temperature` لها دالتان ظاهرتان للخارج (`pub`)، هما `c_to_f` و `f_to_c`، من
> [الفصل 2](02-values-and-variables.md). انقل الوحدة إلى ملفها الخاص. ثم أضف وحدة اختبارات تتحقق من
> أن `c_to_f(100.0) == 212.0` وأن التحويل ذهابًا وإيابًا يعطي القيمة نفسها (لقيمة دقيقة في الأعداد
> العشرية، مثل `0.0`).

## اختبر نفسك

> **اختبر نفسك.**
>
> 1.  ما الفرق بين الحزمة والصندوق والوحدة؟
> 2.  هل العناصر في الوحدة ظاهرة من الخارج أم خاصة افتراضيًا؟ وكيف تغيّر ذلك؟
> 3.  ماذا تفعل `use`؟
> 4.  أي أمر يضيف مكتبة إلى مشروعك؟
> 5.  ماذا يفعل `#[cfg(test)]`؟
> 6.  *من [الفصل 10](10-traits-and-generics.md):* ما قيد السمة؟
> 7.  *من [الفصل 11](11-closures-and-iterators.md):* ماذا تفعل `.collect()`؟
>
> [الإجابات في آخر الكتاب.](answers.md#answers-12-modules-crates-tests)

> **ملخص.**
>
> - تضم الحزمة صناديق. والصندوق شجرة من الوحدات. وتستخدم المسارات `::`.
> - العناصر خاصة إلى أن تكتب `pub`. وتقصّر `use` المسارات.
> - `mod name;` تحمّل وحدة من `name.rs`.
> - `cargo add` تضيف مكتبة. و `Cargo.lock` تثبّت الإصدارات الدقيقة.
> - `#[test]` و `assert_eq!` تكتبان اختبارًا. و `cargo test` يشغّلها كلها.
