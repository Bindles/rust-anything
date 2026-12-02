<!-- i18n: source=35654892 status=draft -->

# السمات والأنواع العامة، بهدوء

<div class="lede">

حتى الآن كانت كل دالة تعمل مع نوع واحد محدد. لكنك كثيرًا ما تريد أن تعمل الشيفرة نفسها مع أنواع
كثيرة: أن تجد أكبر عنصر في أي قائمة من الأشياء القابلة للمقارنة، أو أن تطبع أي شيء يستطيع أن يقول
اسمه. الأنواع العامة والسمات هي طريقة Rust في ذلك. سنكتفي هنا بالخطوة الأولى الهادئة.

</div>

> **ما الذي ستتعلمه.**
>
> - ما الدالة العامة (generic function)، وماذا يعني `T`.
> - ما السمة (trait)، وكيف تنفّذها لأنواعك الخاصة.
> - كيف تقول «أي نوع يستطيع فعل هذا» باستخدام قيد السمة (trait bound).
> - السمات التي ستستخدمها دائمًا: `Debug` و `Display` و `Clone` و `PartialEq`.
> - ماذا يقصد المترجم حين يذكر *مدة الحياة* (lifetime)، وماذا تفعل حيالها الآن.

## لقد استخدمت الأنواع العامة من قبل

انظر إلى الوراء: `Vec<i32>` و `Option<String>` و `HashMap<&str, u32>`. الجزء الذي بين القوسين
الزاويين هو *معامل نوع* (type parameter). النوع `Vec<T>` تعريف واحد يعمل مع أي `T`. وهذا هو النوع
**العام** (generic).

يمكنك أيضًا أن تكتب دوالّ عامة. ابدأ بدالة تجد أكبر عدد في قائمة، للنوع `i32` فقط:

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

**المخرجات**

``` text
9
```

لتجعلها تعمل مع كل نوع، استبدل `i32` بمعامل نوع هو `T`:

> **توقّع أولًا.**
>
> غيّرنا `i32` إلى `T` ولم نغيّر شيئًا آخر. هل ستُترجم الشيفرة؟ ما المشكلة في مقارنة قيمتين من نوع غير
> معروف؟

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

**ما يقوله المترجم**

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

قد يكون `T` *أي* نوع، وليس كل نوع يمكن مقارنته بالعامل `>`. النوع الذي يعني «أي شيء» لا يستطيع فعل
أي شيء، إلى أن تقول ما الذي يجب أن يكون قادرًا عليه. وسطر المساعدة في رسالة المترجم يوضح الطريقة
بالضبط: **قيّد `T` بسمة**.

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

**المخرجات**

``` text
9
1.5
zebra
```

صارت دالة واحدة تعمل مع الأعداد الصحيحة والعشرية والنصوص. تُقرأ العبارة `T: PartialOrd` هكذا: «أي نوع
`T` يمكن مقارنته بالترتيب». وهذا الشرط هو **قيد السمة** (trait bound).

## السمات: سلوك مشترك

**السمة** هي قائمة بما يستطيع النوع فعله. إنها وعد: *كل نوع ينفّذ هذه السمة له هذه الطرق.* وإذا كنت
تعرف الواجهات (interfaces) في Java أو C#‎ أو TypeScript، فالسمة قريبة منها جدًا.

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

**المخرجات**

``` text
Woof!
Tom says meow
```

تسرد `trait Speak { ... }` توقيع الطريقة. أما `impl Speak for Dog { ... }` فتقول: «النوع `Dog` يفي
بهذا الوعد»، وتعطي جسم الطريقة. ويمكن لنوع واحد أن ينفّذ سمات كثيرة.

والآن اكتب دالة تقبل **أي** نوع ينفّذ `Speak`:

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

**المخرجات**

``` text
Listen: Woof!
Listen: Beep.
Beep. Beep.
```

الصيغتان `&impl Speak` و `<T: Speak>` تعنيان الشيء نفسه. الأولى أقصر، والثانية أكثر مرونة. تحوّل Rust
كلًّا منهما إلى شيفرة آلة متخصصة لكل نوع تستخدمه فعلًا، فلا يوجد بحث وقت التشغيل، وتساوي السرعة سرعة
دالة كتبتها يدويًا لكل نوع. يُدفع الثمن وقت البناء: شيفرة أكثر للترجمة وبرنامج أكبر. (في Rust طريقة
أخرى للاختيار وقت التشغيل. وهي لوقت لاحق.)

قد تتضمن السمة طريقة *افتراضية*، يستطيع النوع أن يستخدمها كما هي أو أن يستبدلها:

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

**المخرجات**

``` text
Hello, Ada!
```

## سمات ستستخدمها كل يوم

تعرّف المكتبة القياسية سمات كثيرة. وتظهر قلة منها في كل برنامج تقريبًا.

| السمة        | ما تمنحك إياه                                             | كيف تحصل عليها                     |
|--------------|-----------------------------------------------------------|------------------------------------|
| `Debug`      | الطباعة بالصيغة `{:?}`                                    | `#[derive(Debug)]`                 |
| `Clone`      | `.clone()`                                                | `#[derive(Clone)]`                 |
| `Copy`       | النسخ بدل النقل (للأنواع الصغيرة التي تعيش في المكدس فقط) | `#[derive(Clone, Copy)]`           |
| `PartialEq`  | `==` و `!=`                                               | `#[derive(PartialEq)]`             |
| `PartialOrd` | `<` و `>` وما شابههما                                     | `#[derive(PartialEq, PartialOrd)]` |
| `Display`    | الطباعة بالصيغة `{}`                                      | تكتبها بيدك                        |

تطلب `derive` من المترجم أن يكتب التنفيذ عنك. وهذا نوع له عدة سمات مشتقة:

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

**المخرجات**

``` text
Point { x: 1, y: 2 } Point { x: 1, y: 2 }
equal? true
moved? no: Point is Copy, so a is still usable: 1
```

بما أن النوع `Point` يحمل السمة `Copy`، فإن `let b = a;` تنسخ بدل أن تنقل (قارن مع [الفصل
4](04-ownership.md)).

لا يمكن اشتقاق `Display`، لأنك وحدك تعرف كيف ينبغي أن يبدو نوعك. وبدونها يكون `println!("{}", p)`
خطأً:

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

**ما يقوله المترجم**

``` text
error[E0277]: `Point` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:20
  |
8 |     println!("{}", p);
  |               --   ^ `Point` cannot be formatted with the default formatter
```

إذن اكتبها:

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

**المخرجات**

``` text
(1, 2)
(1, 2)
```

شكل `fmt` واحد دائمًا: تكتب داخل `f` بالماكرو `write!`. وهناك مكافأة: كل نوع ينفّذ `Display` يحصل
مجانًا على `.to_string()`.

> **قادم من لغة أخرى؟.**
>
> - **Java وC#‎ وTypeScript:** السمة تشبه الواجهة. والفروق: يحصل النوع على السمة بكتلة `impl` منفصلة،
>   ويمكنك تنفيذ سمتك أنت لنوع من المكتبة القياسية.
> - **Python:** السمة تشبه البروتوكول (protocol) أو الصنف الأساسي المجرّد (abstract base class).
>   فالسمة `Display` تقابل `__str__`، والسمة `Debug` تقابل `__repr__`، والسمة `PartialEq` تقابل
>   `__eq__`.
> - **C++‎:** الأنواع العامة تشبه القوالب (templates)، مع فرق واحد: يُفحص قيد السمة عند كتابة الدالة،
>   لا عند كل استخدام، فتكون رسائل الخطأ قصيرة. (مفاهيم C++20 تفعل شيئًا مشابهًا.)
> - **Go:** تشبه الواجهة، لكن النوع يقول صراحةً أي السمات ينفّذ.

## نظرة أولى إلى مدد الحياة

ستواجه قريبًا خطأً عن *مدد الحياة*. من الأفضل أن تراه هنا مع شرح هادئ، بدل أن تلقاه لاحقًا على عجل.

> **لوقت لاحق.**
>
> مدد الحياة موضوع أكبر، ولا يحتاج هذا الكتاب إلى أكثر من هذه الصفحة. ونادرًا ما ستكتبها وأنت في
> بداية الطريق.

هذه دالة تعيد الأطول من سلسلتين نصيتين:

**src/main.rs**

``` rust
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**ما يقوله المترجم**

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

تعيد الدالة مرجعًا. ويجب أن يشير المرجع إلى شيء يعيش مدة كافية ([الفصل 5](05-borrowing.md)). والمترجم
يحتاج أن يعرف: هل تُستعار النتيجة من `a` أم من `b`؟ تخبره بذلك **باسم لمدة الحياة**، يُكتب `'a`.
ومعناه: «النتيجة لا تعيش أطول من المدخلات التي جاءت منها».

**src/main.rs**

``` rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**المخرجات**

``` text
hello
```

مدة الحياة هي المدة التي يبقى فيها المرجع صالحًا، و `'a` مجرد اسم لها. وفي التوقيع هي علامة تربط
المراجع الداخلة بالمرجع الخارج. إنها لا تغيّر المدة التي يعيشها أي شيء. وكل ما تفعله أنها تخبر
المترجم كيف ترتبط هذه المراجع ببعضها، فيستطيع أن يفحص شيفرتك. فإذا طلب المترجم واحدة، فأضف العلامة
التي يقترحها كما فعلنا أعلاه. وإذا كان في مدخلات الدالة مرجع واحد فقط (أو كانت طريقة تأخذ `&self`)،
فإن المترجم يضع العلامة عنك. لهذا السبب نجحت ترجمة `first_word(s: &str) -> &str` في [الفصل
5](05-borrowing.md) دونها.

## رتّب الأسطر

> **رتّب الأسطر.**
>
> يعرّف هذا البرنامج سمة اسمها `Area`، وينفّذها للنوع `Square`، ويطبع مساحة. رتّب الأسطر.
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

## جرّبه

> **جرّبه.**
>
> 1.  أضف نوعًا ثالثًا ينفّذ `Speak`، واستدعِ `announce` عليه.
> 2.  أضف `#[derive(Debug)]` إلى `Robot` واطبعه بالصيغة `{:?}`.
> 3.  غيّر `Point` بحيث تكون `a == b` خاطئة، ثم اشتق `PartialOrd` وجرّب `a < b`.
> 4.  في الدالة `longest` احذف `<'a>` واقرأ الخطأ مرة أخرى. ماذا يقول سطر `help:` الآن؟

## اصنعه

> **اصنعه.**
>
> اكتب سمة `Shape` فيها طريقة `fn area(&self) -> f64` وطريقة `fn name(&self) -> String`. نفّذها
> للنوعين `Circle { radius: f64 }` و `Rect { w: f64, h: f64 }`. ثم اكتب دالة عامة
> `fn describe<T: Shape>(shape: &T) -> String` تعيد نصًا مثل `circle: 78.5`.

## اختبر نفسك

> **اختبر نفسك.**
>
> 1.  ماذا يمثّل الحرف `T` في `fn largest<T: PartialOrd>`؟ وماذا تضيف `: PartialOrd`؟
> 2.  ما السمة، في جملة واحدة؟
> 3.  ما الفرق بين `Debug` و `Display`؟ وأيهما يمكنك اشتقاقه؟
> 4.  ماذا يغيّر `#[derive(Clone, Copy)]` في البنية؟
> 5.  ماذا تخبر مدة الحياة مثل `'a` المترجم؟
> 6.  *من [الفصل 7](07-enums-and-match.md):* ما `Option<T>`؟
> 7.  *من [الفصل 4](04-ownership.md):* ما الفرق بين النقل والنسخ؟
>
> [الإجابات في آخر الكتاب.](answers.md#answers-10-traits-and-generics)

> **ملخص.**
>
> - تستخدم الدالة أو النوع العام معامل نوع، مثل `T`، ليعمل مع أنواع كثيرة.
> - السمة مجموعة من الطرق يعد النوع بأن تكون له. و `impl Trait for Type` تفي بالوعد.
> - قيد السمة (`T: Speak` أو `&impl Speak`) يقول ما الذي يجب أن يكون النوع العام قادرًا عليه.
> - تكتب `derive` السمات الشائعة عنك. أما `Display` فتكتبها بنفسك.
> - علامة مدة الحياة مثل `'a` تربط المراجع الداخلة بالمرجع الخارج.
