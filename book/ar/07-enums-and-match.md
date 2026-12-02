<!-- i18n: source=5a18260a status=draft -->

# التعداد و Option و match

<div class="lede">

تقول البنية: «القيمة فيها *هذا وهذا وهذا*». ويقول التعداد: «القيمة هي *هذا أو ذاك أو ذلك*». ومع
`match` يصبح التعداد وسيلة Rust للتعبير عمّا تتركه لغات أخرى لقيمة `null` وللأعلام (flags)
وللتعليقات.

</div>

> **ما الذي ستتعلمه.**
>
> - كيف تعرّف تعدادًا، مع بيانات بداخله ودونها.
> - كيف يختار `match` الإجراء المناسب، ولماذا يجب أن يغطي كل الحالات.
> - ما هو `Option`، وكيف تتجنب Rust القيمة `null`.
> - كيف تعالج `if let` حالة واحدة.

## الاختيار بين أنواع مختلفة

بعض القيم تأتي في أنواع قليلة متمايزة. إشارة المرور حمراء أو صفراء أو خضراء. والقطعة النقدية
الأمريكية قد تكون `Penny` (سنت واحد) أو `Nickel` (5 سنتات) أو `Dime` (10 سنتات) أو `Quarter` (25
سنتًا). **التعداد** (enum، اختصار *enumeration*) يسرد هذه الأنواع، ويسمى كل نوع منها **حالة**
(variant).

**src/main.rs**

``` rust
enum Light {
    Red,
    Yellow,
    Green,
}

fn describe(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        Light::Yellow => "slow down",
        Light::Green => "go",
    }
}

fn main() {
    println!("{}", describe(Light::Red));
    println!("{}", describe(Light::Yellow));
    println!("{}", describe(Light::Green));
}
```

**المخرجات**

``` text
stop
slow down
go
```

تكتب الحالة باسم التعداد ثم `::`، مثل `Light::Red`. قيمة من النوع `Light` هي واحدة من الحالات الثلاث
بالضبط، لا اثنتين معًا ولا شيئًا آخر.

## match

يقارن `match` القيمة بقائمة من **الأنماط** (patterns)، من الأعلى إلى الأسفل. أول نمط ينطبق على
القيمة تُنفَّذ شيفرته (الشكل 11). يسمى كل سطر *فرعًا* (arm): نمط ثم `=>` ثم تعبير. و `match` نفسه تعبير
أيضًا، فهو يعطي قيمة.

<figure>
<img src="figures/match.svg"
alt="الشكل 11. كيف يختار match. يختبر القيمة أمام كل نمط من الأعلى إلى الأسفل، ويفوز أول نمط ينطبق. وإذا نقصت حالة، لا تُترجم الشيفرة إلى برنامج." />
<figcaption aria-hidden="true"><strong>الشكل 11.</strong> كيف يختار match. يختبر القيمة أمام كل نمط
من الأعلى إلى الأسفل، ويفوز أول نمط ينطبق. وإذا نقصت حالة، لا تُترجم الشيفرة إلى برنامج.</figcaption>
</figure>

### يجب أن يغطي match كل الحالات

> **توقّع أولًا.**
>
> ليس في هذا `match` فرع للحالة `Dime`. ماذا تتوقع أن يفعل المترجم؟

**src/main.rs**

``` rust
enum Coin {
    Penny,
    Nickel,
    Dime,
}

fn cents(c: Coin) -> u32 {
    match c {
        Coin::Penny => 1,
        Coin::Nickel => 5,
    }
}

fn main() {
    println!("{}", cents(Coin::Dime));
}
```

**ما يقوله المترجم**

``` text
error[E0004]: non-exhaustive patterns: `Coin::Dime` not covered
  --> src/main.rs:8:11
   |
 8 |     match c {
   |           ^ pattern `Coin::Dime` not covered
```

يرفض المترجم البرنامج. يجب أن يكون `match` **شاملًا** (exhaustive): لكل قيمة ممكنة فرع. وهذه هدية لك.
فحين تضيف حالة جديدة إلى التعداد لاحقًا، يريك المترجم كل `match` في البرنامج صار فيه ثغرة (إلا إذا
انتهى بفرع `_`، فهو يخفي المشكلة). فلا يمكن أن تنسى واحدًا منها.

لتقول «أي شيء آخر»، استعمل النمط `_`:

**src/main.rs**

``` rust
fn main() {
    for n in [0, 1, 7, 15, 42] {
        let kind = match n {
            0 => "zero",
            1 | 2 | 3 => "small",
            4..=10 => "medium",
            x if x % 2 == 0 => "big and even",
            _ => "big and odd",
        };
        println!("{n}: {kind}");
    }
}
```

**المخرجات**

``` text
0: zero
1: small
7: medium
15: big and odd
42: big and even
```

هنا عدة أنماط جديدة: `1 | 2 | 3` تعني «1 أو 2 أو 3»، و `4..=10` مدى من القيم، و `x if x % 2 == 0`
تربط القيمة بالاسم `x` وتضيف شرطًا (يسمى *حارسًا*، guard). أما `_` فتطابق أي قيمة.

## حالات تحمل بيانات

القوة الحقيقية أن الحالة يمكن أن تحمل قيمًا. وقد تحمل كل حالة أشياء مختلفة.

**src/main.rs**

``` rust
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Say(String),
}

fn run(cmd: Command) {
    match cmd {
        Command::Quit => println!("bye"),
        Command::Move { x, y } => println!("moving by {x},{y}"),
        Command::Say(text) => println!("saying: {text}"),
    }
}

fn main() {
    run(Command::Say(String::from("hello")));
    run(Command::Move { x: 3, y: -1 });
    run(Command::Quit);
}
```

**المخرجات**

``` text
saying: hello
moving by 3,-1
bye
```

في الفرع `Command::Say(text)` يفكّك النمط البيانات ويعطيها اسمًا. ولا تصل إلى النص إلا إذا كانت القيمة
فعلًا من الحالة `Say`. في لغات كثيرة تستعمل تسلسلًا هرميًا من الأصناف (classes)، أو بنية فيها حقل «نوع»
وحقول لا معنى لها إلا في بعض الأنواع. أما هنا فيضمن المترجم ألا تقرأ الحقل الخطأ أبدًا.

ويمكن أن تكون للتعداد طرائق أيضًا، داخل كتلة `impl`، تمامًا مثل البنى.

## Option: نهاية null

في لغات كثيرة قيمة خاصة اسمها `null` أو `None` أو `nil` يمكن أن يحملها أي متغير دون أن تدري.
واستعمالها بالخطأ سبب مشهور للانهيار. ليس في Rust قيمة `null`. وبدلًا منها تعرّف المكتبة القياسية
تعدادًا لفكرة «قد توجد قيمة وقد لا توجد»:

``` text
enum Option<T> {
    None,
    Some(T),
}
```

يرمز `T` إلى أي نوع. القيمة من النوع `Option<i32>` هي إما `Some(5)`، أي علبة فيها عدد، وإما `None`،
أي علبة فارغة (الشكل 12). لا تحتاج إلى كتابة `Option::` قبلهما: فالحالتان `Some` و `None` متاحتان في
كل مكان.

<figure>
<img src="figures/option.svg"
alt="الشكل 12. Option علبة قد تكون فارغة. تلزمك Rust بمعالجة الحالتين قبل أن تنظر إلى ما بداخلها." />
<figcaption aria-hidden="true"><strong>الشكل 12.</strong> Option علبة قد تكون فارغة. تلزمك Rust
بمعالجة الحالتين قبل أن تنظر إلى ما بداخلها.</figcaption>
</figure>

الدالة التي قد لا تجد جوابًا تعيد `Option`:

**src/main.rs**

``` rust
fn first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn main() {
    match first_even(&[1, 3, 4, 6]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
    match first_even(&[1, 3, 5]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
}
```

**المخرجات**

``` text
found 4
no even number
```

على من يستدعي الدالة **أن يعالج** الحالة `None`، لأن `match` شامل. ولا يمكنك استعمال `Option<i32>`
كأنه `i32`:

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: Option<i32> = Some(3);
    let c = a + b;
    println!("{c}");
}
```

**ما يقوله المترجم**

``` text
error[E0277]: cannot add `Option<i32>` to `i32`
 --> src/main.rs:4:15
  |
4 |     let c = a + b;
  |               ^ no implementation for `i32 + Option<i32>`
```

هذه هي الحيلة كلها. حالة «قد تكون القيمة غائبة» جزء من النوع، فيجب أن تعالجها قبل أن تصبح القيمة
قابلة للاستعمال. لا يمكن أن يكون `String` في Rust فارغًا بمعنى `null` أبدًا. وإذا كان الشيء قد يغيب،
فنوعه يقول `Option<String>`، ويحاسبك المترجم على ذلك.

> **قادم من لغة أخرى؟.**
>
> - **JavaScript وPython وJava وC#‎:** أي متغير يحمل كائنًا هناك قد يكون `null` أو `None`، ولا تعرف
>   ذلك إلا حين ينهار البرنامج. في Rust وحده `Option` يمكن أن يكون فارغًا، ويفحص المترجم كل استعمال
>   له.
> - **C وC++‎:** فكّر في `Option<&T>` على أنه مؤشر إما صالح وإما فارغ، والمترجم يفرض عليك فحص الفراغ.

## اختصارات للتعامل مع Option

كتابة `match` كامل لكل `Option` تطول. وثلاثة اختصارات تغطي معظم الحالات.

**`if let`** تنفّذ شيفرة لنمط واحد وتتجاهل الباقي:

**src/main.rs**

``` rust
fn main() {
    let maybe_name: Option<&str> = Some("Ada");

    if let Some(name) = maybe_name {
        println!("hello, {name}");
    }
}
```

**المخرجات**

``` text
hello, Ada
```

**`unwrap_or`** تعطي قيمة افتراضية إذا كانت العلبة فارغة:

**src/main.rs**

``` rust
fn main() {
    let scores = [90, 85, 77];
    let best = scores.iter().max().unwrap_or(&0);
    println!("best = {best}");

    let nothing: [i32; 0] = [];
    println!("best = {}", nothing.iter().max().unwrap_or(&0));
}
```

**المخرجات**

``` text
best = 90
best = 0
```

**`unwrap` و `expect`** تُخرجان القيمة، و**توقفان البرنامج** إذا كانت العلبة فارغة. لا بأس بهما في
التجارب السريعة، أو حين تكون متأكدًا من وجود القيمة. لا تستعملهما مع قيم تأتي من العالم الخارجي. يريك
[الفصل 9](09-errors.md) ما تستعمله بدلًا منهما.

## رتّب الأسطر

> **رتّب الأسطر.**
>
> يطبع هذا البرنامج `stop` للحالة `Red` و `go` لأي حالة أخرى. رتّب الأسطر.
>
> ``` text
>     }
>         _ => "go",
>     match light {
>         Light::Red => "stop",
> fn main() {
>     println!("{}", name(Light::Red));
>     println!("{}", name(Light::Green));
> fn name(light: Light) -> &'static str {
> }
> enum Light { Red, Green }
> }
> ```

## جرّبه

> **جرّبه.**
>
> 1.  أضف الحالة `Light::Flashing` إلى المثال الأول، واقرأ الخطأ. إلى أي سطر يشير؟
> 2.  في مثال `Command` أضف الحالة `Shout(String)` وانظر في كم موضعًا يجبرك المترجم على التحديث.
> 3.  استعمل `if let Some(n) = first_even(&[2, 4])` لطباعة `n`.
> 4.  جرّب `.unwrap()` على `first_even(&[1, 3])` واقرأ رسالة التوقف الطارئ.

## اصنعه

> **اصنعه.**
>
> اكتب تعدادًا `Shape` بالحالات `Circle(f64)` (نصف القطر) و `Rect { w: f64, h: f64 }` و
> `Square(f64)`. أضف طريقة `area(&self) -> f64` تستعمل `match`. وللدائرة استعمل
> `std::f64::consts::PI * r * r`.
>
> ثم اكتب `fn largest_area(shapes: &[Shape]) -> Option<f64>` تعيد أكبر مساحة، أو `None` إذا كانت
> القائمة فارغة.

## اختبر نفسك

> **اختبر نفسك.**
>
> 1.  ماذا يعني أن `match` *شامل* (exhaustive)؟ ولماذا هذا مفيد؟
> 2.  ما الفرق بين `Some(5)` و `None`؟
> 3.  لماذا لا يمكنك جمع `Option<i32>` مع `i32`؟
> 4.  متى تفضّل `if let` على `match`؟
> 5.  ماذا يعني `_` في النمط؟
> 6.  *من [الفصل 6](06-structs-and-methods.md):* ما الفرق بين `&self` و `&mut self`؟
> 7.  *من [الفصل 5](05-borrowing.md):* كم مرجعًا من النوع `&mut` إلى قيمة واحدة يمكن أن يبقى حيًّا في
>     الوقت نفسه؟
>
> [الإجابات في آخر الكتاب.](answers.md#answers-07-enums-and-match)

> **ملخص.**
>
> - التعداد قيمة هي واحدة من عدة حالات، ويمكن أن تحمل الحالة بيانات.
> - يقارن `match` القيمة بالأنماط، ويجب أن يغطي كل الحالات.
> - `Option<T>` إما `Some(value)` وإما `None`. ولا توجد قيمة `null` في Rust.
> - `if let` تعالج حالة واحدة. و `unwrap_or` تعطي قيمة افتراضية. و `unwrap` يوقف البرنامج عند
>   `None`.
