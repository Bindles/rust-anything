<!-- i18n: source=a09ed981 status=draft -->

# المجموعات: Vec و String و HashMap

<div class="lede">

للمصفوفات حجم ثابت. أما البرامج الحقيقية فتحتاج إلى قوائم تكبر، ونصوص تتغير، وبحث بالاسم. وتعطيك
المكتبة القياسية ثلاث مجموعات لذلك، وهي تغطي معظم ما يحتاج إليه من يبدأ تعلّم Rust.

</div>

> **ما الذي ستتعلمه.**
>
> - كيف تستعمل `Vec<T>`، وهي قائمة قابلة للنمو.
> - كيف تعمل `String` فعلًا، ولماذا لا يمكنك الوصول إلى محارفها برقم.
> - كيف تستعمل `HashMap<K, V>` للبحث عن القيم بالمفتاح.
> - كيف تنطبق الملكية والاستعارة على القيم داخل المجموعات.

## Vec: قائمة تكبر

تحمل `Vec<T>` (تُنطق «فيكتور»، أي متجه) أي عدد من القيم من نوع واحد `T`، الواحدة بعد الأخرى. وتعيش
القيم في الكومة (heap)، فيمكن أن تكبر القائمة أثناء تشغيل البرنامج.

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

**المخرجات**

``` text
[90, 75, 82]
first = 90, count = 3
[60, 99]
```

تصنع `Vec::new()` قائمة فارغة، وتضيف `push` إلى نهايتها. ويصنع الماكرو `vec![...]` قائمة بقيم أولية.
وتقرأ عنصرًا بالصيغة `scores[0]`، والعدّ يبدأ من الصفر.

### عندما يكون الفهرس خطأ

> **توقّع أولًا.**
>
> ماذا يحدث إذا طلبت عنصرًا غير موجود، مثل `v[99]` في قائمة من ثلاثة عناصر؟

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    println!("{}", v[99]);
}
```

**ما يقوله البرنامج**

``` text
index out of bounds: the len is 3 but the index is 99
```

يتوقف البرنامج *توقفًا طارئًا* (panic). وهذه طريقة آمنة للفشل: ينتهي البرنامج برسالة، بدل أن يقرأ
ذاكرة ليست لك كما قد يحدث في C. وإذا كان غياب العنصر أمرًا عاديًا وليس علّة، فاستعمل `get`، وهي تعيد
`Option`:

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

**المخرجات**

``` text
no item at 99
Some(2)
```

### المرور على عناصر Vec

استعمل `for`. استعر القائمة بالعلامة `&` لتقرأ، أو بالعلامة `&mut` لتغيّر كل عنصر. أما إذا كتبت
`for x in v` دون استعارة، فإن الحلقة **تأخذ** القائمة، لأن `for` تنقل ما تمرّ عليه.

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

**المخرجات**

``` text
read 1
read 2
read 3
[10, 20, 30]
```

في الحلقة الثانية، `x` من النوع `&mut i32`: مرجع إلى العنصر. والعلامة `*` في `*x *= 10` تعني «الشيء
الذي يشير إليه `x`». تحتاج إليها لتغيّر العدد نفسه.

وقد قابلت هنا أيضًا القاعدة التي رأيتها في [الفصل 5](05-borrowing.md). لا يمكنك استعمال `push` على
`v` بينما حلقة تقرؤها. فالحلقة تمسك مرجعًا من النوع `&`، وعلى الكاتب أن ينتظر.

### كيف تكبر Vec

تحتفظ `Vec` بمساحة احتياطية، حتى لا تحتاج معظم عمليات `push` إلى ذاكرة جديدة. و*طولها* (length) هو
عدد العناصر التي تحملها. أما *سعتها* (capacity) فهي عدد العناصر التي يتسع لها مكانها. وحين تمتلئ،
تطلب كتلة أكبر، وعادة بضعف الحجم، وتنقل العناصر إليها. وقد قِسنا ذلك (الشكل 13). لا تحتاج إلى إدارة
هذا بنفسك. لكن من المفيد أن تعرفه، لأنه يفسّر لماذا قد يُبطل `push` في [الفصل 5](05-borrowing.md)
مرجعًا.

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

**المخرجات**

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
alt="الشكل 13. سعة Vec&lt;i32&gt; أثناء إضافة 100 قيمة. الأرقام الدقيقة تفصيل في التنفيذ، وقد تتغير في إصدارات أخرى من Rust." />
<figcaption aria-hidden="true"><strong>الشكل 13.</strong> سعة <code>Vec&lt;i32&gt;</code> أثناء
إضافة 100 قيمة. الأرقام الدقيقة تفصيل في التنفيذ، وقد تتغير في إصدارات أخرى من Rust.</figcaption>
</figure>

## String: نص ينمو

`String` هي `Vec` من البايتات المعروف أنها نص صالح. ولهذا تتصرفان بالطريقة نفسها. تصنع واحدة، وتضيف
إليها، وتضم السلاسل النصية:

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

**المخرجات**

``` text
hello world
tic-tac
Ada wrote 3 programs
```

انظر إلى `a + "-" + &b`. العامل `+` يأخذ `a` بالقيمة، فتُنقل `a` ولا يمكن استعمالها بعد ذلك. والطرف
الأيمن نص مستعار. أما الماكرو `format!` فهو الطريقة السهلة: يعمل مثل `println!` ويعيد `String`
جديدة، ولا ينقل شيئًا.

### لماذا لا يمكنك فهرسة String

ربما جرّبت `s[0]` في لغة أخرى. أما Rust فترفض.

**src/main.rs**

``` rust
fn main() {
    let s = String::from("hello");
    let c = s[0];
    println!("{c}");
}
```

**ما يقوله المترجم**

``` text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:15
  |
3 |     let c = s[0];
  |               ^ string indices are ranges of `usize`
```

السبب هو Unicode. يُخزَّن النص بترميز UTF-8، وفيه قد يأخذ المحرف الواحد من بايت واحد إلى 4 بايتات. وقد
يكون البايت 0 نصف محرف. عدّ البايتات والمحارف في `"héllo"`:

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

**المخرجات**

``` text
bytes = 6, chars = 5
a
ñ
b
```

تعدّ `len()` **البايتات**. و `é` تأخذ بايتين. استعمل `.chars()` للمرور على المحارف (الحرف المشكّل الذي
يُكتب من جزأين يُحسب محرفين)، ولا تقتطع شريحة بمدى (`&s[0..2]`) إلا إذا كنت متأكدًا من مواضع البايتات.
والشريحة التي تقطع محرفًا من منتصفه تسبب توقفًا طارئًا. هذه الصرامة تمنع عائلة كاملة من علل النصوص.

## HashMap: البحث بالمفتاح

تخزّن `HashMap<K, V>` أزواجًا: مفتاحًا من النوع `K` وقيمة من النوع `V`. تطلب القيمة بمفتاحها فتُوجد
بسرعة. وهي ما تسميه لغات أخرى قاموسًا (dictionary) أو خريطة (map) أو كائنًا (object).

وهي ليست في المقدمة التلقائية (prelude)، فأدخلها باستعمال `use`:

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

**المخرجات**

``` text
Some(36)
None
2
Some(37)
```

تعيد `get` قيمة `Option`، لأن المفتاح قد لا يوجد. وإدراج مفتاح موجود يستبدل قيمته. ولأن المفاتيح هنا
قيم `String` مملوكة، فإن `insert` تأخذها: يصبح الجدول هو المالك.

### العدّ باستعمال entry

عمل شائع جدًا هو «أضف واحدًا إلى عدّاد هذا المفتاح، وابدأ من صفر إذا كان جديدًا». والطريقة `entry` تفعل
ذلك في سطر واحد:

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

**المخرجات**

``` text
and: 2
bat: 1
cat: 1
hat: 1
the: 3
```

اقرأ السطر الأهم على أجزاء. `counts.entry(word)` تبحث عن المفتاح. و `.or_insert(0)` تضع القيمة `0`
إذا كان المفتاح جديدًا، وفي الحالتين تعيد مرجعًا قابلًا للتعديل إلى القيمة. ثم تضيف `*` و `+= 1` واحدًا.

> **انتبه.**
>
> ليس في `HashMap` **ترتيب ثابت**. وإذا طبعتها بحلقة، فقد يختلف الترتيب من تشغيل إلى آخر. اجمع
> العناصر في `Vec` ورتّبها أولًا، كما يفعل المثال، كلما كان الترتيب مهمًا.

> **قادم من لغة أخرى؟.**
>
> - **Python:** `Vec` هي `list`، و `HashMap` هي `dict`. يتذكر `dict` في Python ترتيب الإدراج، أما
>   `HashMap` في Rust فلا. و `Vec` المرتبة تشبه `sorted(d.items())`.
> - **JavaScript:** `Vec` هي `Array`، و `HashMap` هي `Map`. وقوائم Rust تحمل نوعًا واحدًا فقط.
> - **Java وC#‎:** `Vec<T>` تقابل `ArrayList<T>`/`List<T>`، و `HashMap<K, V>` تقابل
>   `HashMap`/`Dictionary`.

## رتّب الأسطر

> **رتّب الأسطر.**
>
> يحتفظ هذا البرنامج بالدرجات التي تزيد على 50 من قائمة، ويطبع عددها. رتّب الأسطر.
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

## جرّبه

> **جرّبه.**
>
> 1.  أضف سطرًا يزيل آخر عنصر من `scores`: `let last = scores.pop();`. ما نوع `last`؟
> 2.  في مثال العدّ، عدّ **حروف** الكلمة بدل كلماتها. استعمل `.chars()`.
> 3.  جرّب `let c = s.chars().nth(0);` على `String`. ماذا تعيد؟
> 4.  ضع `v.push(4)` داخل حلقة `for x in &v` واقرأ الخطأ.

## اصنعه

> **اصنعه.**
>
> اكتب برنامجًا يخزّن في جدول تجزئة أرقام هاتف مربوطة بأسماء أصحابها، ويضيف ثلاثة مدخلات، ثم يبحث عن
> اسمين: أحدهما موجود والآخر غير موجود. اطبع `not found` للاسم غير الموجود باستعمال `match`.
>
> تمرين إضافي: اكتب `fn longest(words: &[String]) -> Option<&String>` تعيد أطول كلمة، أو `None` إذا
> كانت القائمة فارغة.

## اختبر نفسك

> **اختبر نفسك.**
>
> 1.  ماذا تعيد `Vec::get(i)`، وبماذا تختلف عن `v[i]`؟
> 2.  لماذا تمنعك `for x in v` من استعمال `v` بعد الحلقة، وماذا تكتب لتبقى `v` معك؟
> 3.  لماذا لا تسمح Rust بالصيغة `my_string[0]`؟
> 4.  ماذا يفعل السطر `*counts.entry(word).or_insert(0) += 1;`؟
> 5.  لماذا يجب أن ترتّب قبل أن تطبع `HashMap`؟
> 6.  *من [الفصل 7](07-enums-and-match.md):* ما الحالتان في `Option<T>`؟
> 7.  *من [الفصل 5](05-borrowing.md):* لماذا لا يمكنك استعمال `push` على `Vec` بينما تمسك مرجعًا إلى
>     أحد عناصرها؟
>
> [الإجابات في آخر الكتاب.](answers.md#answers-08-collections)

> **ملخص.**
>
> - `Vec<T>` قائمة قابلة للنمو. استعمل `get` حين يكون غياب العنصر أمرًا عاديًا.
> - `String` نص قابل للنمو يُخزَّن بترميز UTF-8. لا يمكنك فهرسته برقم، لكن يمكنك المرور على `chars()`
>   الخاصة به.
> - تبحث `HashMap<K, V>` عن القيم بالمفتاح. و `entry(...).or_insert(...)` هي طريقة العدّ أو التجميع.
> - المجموعات تملك عناصرها. استعرها (`&` و `&mut`) لتقرأ أو تغيّر دون أن تأخذها.
