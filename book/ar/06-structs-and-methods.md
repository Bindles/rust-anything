<!-- i18n: source=c739cd00 status=draft -->

# البنى والطرائق

<div class="lede">

الأعداد والنصوص لا تكفي معظم البرامج. للحساب المصرفي مالك ورصيد. وللكتاب عنوان وعدد صفحات. تتيح لك
*البنية* أن تجمع قيمًا مترابطة تحت اسم واحد، وأن تمنحها سلوكًا.

</div>

> **ما الذي ستتعلمه.**
>
> - كيف تعرّف بنية وتنشئ قيمًا منها.
> - كيف تطبع بنية لأغراض التصحيح.
> - كيف تضيف طرائق ودوال مرتبطة باستخدام `impl`.
> - كيف ترتبط `&self` و `&mut self` و `self` بالملكية والاستعارة.

## تجميع البيانات في بنية

**البنية** (struct) نوع تصمّمه أنت. تسرد **حقولها** (fields)، ولكل حقل اسم ونوع.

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

**المخرجات**

``` text
The Rust Programming Language has 560 pages
finished? false
```

تصنع قيمة بكتابة اسم البنية وإعطاء كل حقل قيمة، بأي ترتيب. وتصل إلى حقل بنقطة.

ولتغيير حقل، يجب أن يكون المتغير كله `mut`. لا تسمح Rust بأن تعلّم حقولًا مفردة بأنها قابلة للتعديل.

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

**المخرجات**

``` text
Dune (412 pages) finished: true
```

حين يكون لمتغير الاسم نفسه الذي لحقل، يمكنك كتابة الاسم مرة واحدة. هذا هو *اختصار تهيئة الحقول*
(field init shorthand):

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

**المخرجات**

``` text
(3, 4)
```

### تملك البنية حقولها

*تملك* البنية القيم التي بداخلها. تملك البنية `Book` أعلاه السلسلة النصية `title`. وحين تُسقَط `Book`
يُسقَط `title` معها. وتنطبق كل قواعد [الفصل 4](04-ownership.md): نقل بنية ينقل كل ما بداخلها، ولا تكون
البنية `Copy` إلا إذا طلبت ذلك وكان كل حقل فيها `Copy`.

## طباعة بنية

إذا جرّبت `println!("{}", book)` فلن تُترجم الشيفرة، لأن Rust لا تعرف الشكل الذي تريد أن تظهر به
`Book`. وللتصحيح أضف سطرًا واحدًا فوق البنية: `#[derive(Debug)]`. وهو يطلب من المترجم أن يكتب الشيفرة
عنك. ثم استخدم `{:?}`، أو `{:#?}` للحصول على صيغة موزعة على أسطر كثيرة.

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

**المخرجات**

``` text
Book { title: "Dune", pages: 412 }
Book {
    title: "Dune",
    pages: 412,
}
Dune / 412
```

## الطرائق

**الطريقة** (method) دالة تنتمي إلى بنية. تكتب الطرائق داخل كتلة `impl` (اختصار للكلمة الإنجليزية
*implementation* أي «التنفيذ»). والمعامل الأول للطريقة هو دائمًا `self`، وهو يمثل القيمة التي تُستدعى
عليها الطريقة.

> **توقّع أولًا.**
>
> في هذه الشيفرة طريقة اسمها `area`. قبل أن تشغّلها، استنتج ما ستطبعه. انظر إلى الصيغ الثلاث لكتابة
> `self`. ماذا تظن أن كل واحدة منها تعني؟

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

**المخرجات**

``` text
area = 1500
can hold small? true
after grow: 35 x 55
```

تُستدعى الطريقة بنقطة: `big.area()`. وتمرّر Rust المتغير `big` على أنه `self` نيابةً عنك. والصيغ الثلاث
للمعامل `self` هي قواعد الملكية في شكل جديد:

| الصيغة      | المعنى                                     | الفصل |
|-------------|--------------------------------------------|-------|
| `&self`     | تستعير القيمة **لقراءتها**.                | 5     |
| `&mut self` | تستعير القيمة **لتغييرها**.                | 5     |
| `self`      | **تأخذ** القيمة. يفقدها من استدعى الطريقة. | 4     |

تستخدم معظم الطرائق `&self`. استخدم `&mut self` حين تغيّر الطريقة القيمة، واستخدم `self` نادرًا: مثلًا
حين تحوّل الطريقة القيمة إلى شيء مختلف.

## الدوال المرتبطة

الدالة التي في كتلة `impl` و**ليس** فيها `self` تسمى *دالة مرتبطة* (associated function). تستدعيها
باستخدام `::` واسم النوع. والمثال المعتاد دالة تنشئ قيمة، وغالبًا ما يكون اسمها `new`. وقد استخدمت
واحدة بالفعل: `String::from`.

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

**المخرجات**

``` text
Rectangle { width: 3, height: 4 } Rectangle { width: 5, height: 5 }
3 x 5
```

يمكنك أن تكتب ما شئت من كتل `impl`. وهي مفيدة لتجميع الدوال المترابطة.

> **قادم من لغة أخرى؟.**
>
> - **Python:** يشبه `&self` المعامل `self`، لكن Rust تحدد صراحةً هل تقرأ الطريقة القيمة أم تغيّرها أم
>   تستهلكها. ولا يوجد `__init__`: تُصنع البنية بحقولها، أما `new` فمجرد عُرف متبع.
> - **JavaScript وJava:** لا توجد في Rust أصناف (classes) ولا وراثة. تحمل البنية البيانات، ويضيف
>   `impl` الطرائق. ولمشاركة السلوك بين الأنواع ستستخدم *السمات* (traits) في [الفصل
>   10](10-traits-and-generics.md).
> - **C وC++‎:** البنية في Rust تشبه `struct` في C، أما `impl` فيشبه الدوال الأعضاء (member
>   functions). ولا يوجد مؤشر مخفي: فالعلامة `&self` صريحة.

## بنى الصفوف (tuple structs)

يمكن أن تكون للبنية أيضًا حقول بلا أسماء. وهذا مفيد حين يكون من المفيد أن يحمل الشيء كله اسمًا، من دون
حاجة إلى أسماء لأجزائه.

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

**المخرجات**

``` text
2.5 m
rgb(255, 165, 0)
```

النوع `Meters` والنوع العادي `f64` مختلفان، فلا يمكنك تمرير عدد مجرد حيث تُنتظر مسافة.

## رتّب الأسطر

> **رتّب الأسطر.**
>
> يعرّف هذا البرنامج بنية `Counter` لها طريقة `increment`، ثم يستخدمها. رتّب الأسطر.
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

## جرّبه

> **جرّبه.**
>
> 1.  أضف `#[derive(Debug)]` إلى `Book` واطبعها باستخدام `{:#?}`.
> 2.  أضف إلى `Book` الطريقة `fn is_long(&self) -> bool` التي تعيد `true` إذا زاد عدد الصفحات على
>     500.
> 3.  اجعل `grow` تأخذ `&self` بدلًا من `&mut self` واقرأ الخطأ.
> 4.  أضف إلى `Book` الطريقة `fn finish(&mut self)` التي تضبط `finished` على `true`.

## اصنعه

> **اصنعه.**
>
> ابنِ بنية `BankAccount` فيها `owner: String` و `balance: i64`.
>
> - تنشئ الدالة `BankAccount::new(owner: &str) -> BankAccount` حسابًا يبدأ رصيده من `0`. (استخدم
>   `owner.to_string()`.)
> - الطريقة `deposit(&mut self, amount: i64)` تضيف المبلغ إلى الرصيد.
> - الطريقة `withdraw(&mut self, amount: i64) -> bool` تطرح المبلغ من الرصيد وتعيد `true` فقط إذا
>   كان المال كافيًا. وإلا فلا تغيّر شيئًا وتعيد `false`.
> - الطريقة `describe(&self) -> String` تعيد نصًا مثل `Ada: 80`. (استخدم `format!("{}: {}", ...)`،
>   الذي يعمل مثل `println!` لكنه يعيد `String` بدلًا من أن يطبع.)
>
> أنشئ حسابًا، وأجرِ بعض الإيداعات وسحبًا واحدًا فاشلًا، ثم اطبع النتائج.

## اختبر نفسك

> **اختبر نفسك.**
>
> 1.  ما الفرق بين الطريقة والدالة المرتبطة؟
> 2.  ما الصيغ الثلاث للمعامل الأول، وماذا تعني كل منها بالنسبة إلى الملكية؟
> 3.  ماذا تضيف فوق البنية لكي يعمل `{:?}`؟
> 4.  هل يمكنك أن تجعل حقلًا واحدًا فقط من البنية قابلًا للتعديل؟
> 5.  *من [الفصل 5](05-borrowing.md):* لماذا لا يمكنك استدعاء `big.grow(5)` إذا صُنع `big` باستخدام
>     `let` عادية؟
> 6.  *من [الفصل 4](04-ownership.md):* إذا أخذت دالة المعامل `book: Book` بالقيمة، فماذا يحدث
>     لمتغيرك؟
>
> [الإجابات في آخر الكتاب.](answers.md#answers-06-structs-and-methods)

> **ملخص.**
>
> - تجمع البنية حقولًا مسمّاة في نوع واحد، وتملك ما بداخلها.
> - يتيح لك `#[derive(Debug)]` طباعتها باستخدام `{:?}` و `{:#?}`.
> - تعيش الطرائق في كتل `impl`. الصيغة `&self` تقرأ، والصيغة `&mut self` تغيّر، والصيغة `self`
>   تستهلك.
> - الدوال التي بلا `self`، مثل `new`، تُستدعى باستخدام `::`.
