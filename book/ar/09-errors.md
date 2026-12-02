<!-- i18n: source=ea6859c1 status=draft -->

# معالجة الأخطاء

<div class="lede">

تسوء الأمور أحيانًا: ملف مفقود، أو مستخدم يكتب «forty» حيث يجب أن يكون رقم، أو طلب شبكة يفشل. تعامل
Rust هذه الحالات على أنها جزء من نوع الدالة، فلا يمكنك أن تنساها. يريك هذا الفصل كيف.

</div>

> **ما الذي ستتعلمه.**
>
> - الفرق بين العلّة (التوقف الطارئ، panic) والفشل المتوقع (`Result`).
> - كيف يعمل `Result<T, E>`، وكيف تعالجه باستعمال `match`.
> - كيف يمرّر العامل `?` الخطأ إلى من استدعى الدالة.
> - متى يكون استعمال `unwrap` و `expect` مقبولًا.

## نوعان من الفشل

تقسم Rust حالات الفشل إلى مجموعتين.

- **العلل.** البرنامج في وضع يُفترض أنه مستحيل: فهرس بعد نهاية القائمة، أو قيمة كان يفترض أن تكون
  موجودة. والتصرف الصحيح هو التوقف، وبصوت عالٍ. تسمي Rust هذا **توقفًا طارئًا** (panic).
- **حالات الفشل المتوقعة.** قد لا يوجد ملف. وقد لا يكون المدخل رقمًا. هذه أمور عادية، وعلى البرنامج
  أن يقرر ما يفعله. وتعيدها Rust على شكل **`Result`**.

صادفت التوقف الطارئ من قبل: `v[99]` على قائمة قصيرة. ويمكنك أن تسببه بنفسك بالماكرو
`panic!("message")`، أو باستعمال `unwrap` على شيء فشل:

> **توقّع أولًا.**
>
> `"forty"` ليست رقمًا. ماذا تتوقع أن تفعل `parse`، وماذا يفعل `unwrap` بنتيجتها؟

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "forty".parse().unwrap();
    println!("{n}");
}
```

**ما يقوله البرنامج**

``` text
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

يطبع التوقف الطارئ المكان والسبب، وينتهي البرنامج برمز خروج لا يساوي صفرًا. وهذا مقبول إذا كان الأمر
علّة. لكنه غير مقبول في شيء يستطيع المستخدم أن يسببه بالكتابة، ولهذا يهمك القسم التالي.

## Result: نجاح أو فشل على شكل قيمة

الدالة `parse` لا تخمّن. إنها تعيد `Result`، وهو تعداد من المكتبة القياسية:

``` text
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

تحمل `Ok(value)` القيمة الناجحة، من النوع `T`. وتحمل `Err(error)` الخطأ، من النوع `E`. هذه هي فكرة
`Option` نفسها في [الفصل 7](07-enums-and-match.md)، مع سبب مرفق بالفشل. استعمل `match` لمعالجة
الحالتين:

**src/main.rs**

``` rust
fn main() {
    for text in ["42", "forty", "-7"] {
        match text.parse::<i32>() {
            Ok(n) => println!("{text:>6} -> number {n}"),
            Err(e) => println!("{text:>6} -> not a number ({e})"),
        }
    }
}
```

**المخرجات**

``` text
    42 -> number 42
 forty -> not a number (invalid digit found in string)
    -7 -> number -7
```

تخبر `parse::<i32>()` الدالة `parse` بالنوع الذي عليها أن تنتجه. وتسمى الصيغة الصغيرة `::<i32>`
*turbofish*، وتُكتب حين لا تستطيع Rust استنتاج النوع بنفسها.

## إعادة Result من دوالك

عندما قد تفشل دالة من دوالك، أعد `Result`. هنا الخطأ مجرد `String`، وهذا يكفي لأول برنامج:

**src/main.rs**

``` rust
fn parse_age(text: &str) -> Result<u32, String> {
    let age: u32 = match text.trim().parse() {
        Ok(n) => n,
        Err(_) => return Err(format!("'{text}' is not a number")),
    };
    if age > 150 {
        return Err(format!("{age} is too old to be true"));
    }
    Ok(age)
}

fn main() {
    for input in ["36", " 12 ", "abc", "200"] {
        match parse_age(input) {
            Ok(age) => println!("age {age}"),
            Err(msg) => println!("problem: {msg}"),
        }
    }
}
```

**المخرجات**

``` text
age 36
age 12
problem: 'abc' is not a number
problem: 200 is too old to be true
```

التوقيع `Result<u32, String>` وعد لكل من يستدعي الدالة: *ستحصل على عمر، أو ستحصل على رسالة تشرح
لماذا لم تحصل عليه.* ولا يستطيع المستدعي أن يستعمل العمر قبل أن يعالج حالة `Err`.

## عامل ?

حين تستدعي دالة واحدة عدة أشياء قد تفشل، تصير معالجة كل واحد باستعمال `match` مزعجة. والعامل `?`
يفعل الشيء المعتاد نيابةً عنك: إذا كانت القيمة `Ok`، يستخرج القيمة ويكمل. وإذا كانت `Err`، فإنه
**يعيد هذا الخطأ من الدالة الحالية فورًا** (الشكل 14).

<figure>
<img src="figures/result.svg"
alt="الشكل 14. ثلاث خطوات، قد تفشل كل منها. عند كل علامة ? إما أن يبقى البرنامج على مسار Ok أو يغادر إلى مسار Err ويتخطى الباقي." />
<figcaption aria-hidden="true"><strong>الشكل 14.</strong> ثلاث خطوات، قد تفشل كل منها. عند كل علامة
? إما أن يبقى البرنامج على مسار Ok أو يغادر إلى مسار Err ويتخطى الباقي.</figcaption>
</figure>

**src/main.rs**

``` rust
use std::num::ParseIntError;

fn sum_numbers(text: &str) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for part in text.split(',') {
        let n: i32 = part.trim().parse()?;
        total += n;
    }
    Ok(total)
}

fn main() {
    println!("{:?}", sum_numbers("1, 2, 3"));
    println!("{:?}", sum_numbers("1, x, 3"));
}
```

**المخرجات**

``` text
Ok(6)
Err(ParseIntError { kind: InvalidDigit })
```

السطر `part.trim().parse()?` هو لبّ الموضوع. عند رقم غير صالح تتوقف `sum_numbers` في تلك اللحظة وتعطي
الخطأ لمن استدعاها. لا يوجد `match`، ولا يمكن تجاهل الخطأ. والعلامة `?` اختصار لعبارة «أو أعد
الخطأ». وهي تحوّل الخطأ أيضًا إلى نوع الخطأ الذي تعيده الدالة، ولهذا يستطيع `Box<dyn Error>` أن يقبل
أي خطأ قياسي.

لا يمكنك استعمال `?` إلا داخل دالة تعيد هي نفسها `Result` (أو `Option`). و `main` لا تعيد شيئًا
افتراضيًا، فهذا يفشل:

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "42".parse()?;
    println!("{n}");
}
```

**ما يقوله المترجم**

``` text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:30
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = "42".parse()?;
  |                              ^ cannot use the `?` operator in a function that returns `()`
```

تقترح رسالة المترجم الكاملة الحل أيضًا: اجعل `main` تعيد `Result`. والنوع المعتاد لمن يبدأ هو
`Result<(), Box<dyn Error>>`. اقرأه هكذا: «لا شيء عند النجاح، أو *أي نوع من الأخطاء* عند الفشل».
والنوع `Box<dyn Error>` علبة تستطيع أن تحمل أي نوع من الأخطاء، فيعمل `?` مع جميعها.

**src/main.rs**

``` rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "forty".parse()?;
    println!("{n}");
    Ok(())
}
```

**ما يقوله البرنامج**

``` text
Error: ParseIntError { kind: InvalidDigit }
```

عندما تعيد `main` قيمة `Err`، يطبعها البرنامج وينتهي برمز فشل. وعندما يسير كل شيء على ما يرام، تنتهي
`main` بالقيمة `Ok(())`: القوسان الفارغان `()` تعنيان «لا شيء لإعادته»، و `Ok` تغلّفهما. وهذا النمط
هو أساس مشروع [الفصل 13](13-project-wordfreq.md).

## تحويل Option إلى Result

أحيانًا يكون عندك `Option` وتريد خطأً له سبب. تفعل `ok_or` ذلك:

**src/main.rs**

``` rust
fn first_word(text: &str) -> Result<&str, String> {
    text.split_whitespace()
        .next()
        .ok_or(String::from("the text is empty"))
}

fn main() {
    println!("{:?}", first_word("hello there"));
    println!("{:?}", first_word("   "));
}
```

**المخرجات**

``` text
Ok("hello")
Err("the text is empty")
```

## قراءة المدخلات

يحصل البرنامج الحقيقي على نصه من المستخدم. يقرأ هذا البرنامج سطرًا واحدًا ويحاول تحويله إلى رقم. لا
يمكنك تشغيله ضمن هذا الكتاب لأنه ينتظرك، لكن يمكنك تشغيله بنفسك بالأمر `cargo run`:

**src/main.rs**

``` rust
use std::io;

fn main() {
    println!("Type a number:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("could not read the line");

    match input.trim().parse::<i32>() {
        Ok(n) => println!("double is {}", n * 2),
        Err(_) => println!("that was not a number"),
    }
}
```

تعيد `read_line` قيمة `Result` أيضًا، لأن القراءة قد تفشل. وهنا نستعمل `expect`، التي توقف البرنامج
برسالتنا. وهذا مقبول في برنامج صغير. أما أداة يعتمد عليها الناس فتستعمل `?`. والسطر
`read_line(&mut input)` يُعير `String` الخاصة بنا بصيغة `&mut`، فتضيف `read_line` النص المكتوب إليها
([الفصل 5](05-borrowing.md) مرة أخرى).

## متى يكون unwrap مقبولًا؟

تحوّل `unwrap()` و `expect("why this cannot fail")` الخطأ إلى توقف طارئ. استعملهما:

- **في الأمثلة والتجارب السريعة**، حيث لا بأس بتوقف البرنامج،
- **في الاختبارات**، حيث التوقف الطارئ هو طريقة فشل الاختبار،
- **حين تعرف أن الفشل مستحيل**، كتحليل قيمة حرفية كتبتها للتو: `"42".parse::<i32>().unwrap()`.

وإذا استعملت `expect`، فاكتب *سبب* نجاح الاستدعاء. وعندما يفشل، تعرف ما كان يظنه كاتب الشيفرة:

``` text
the list should not be empty
```

لا تستعملهما مع أي شيء قد يخطئ فيه مستخدم أو ملف أو شبكة. في تلك الحالات أعد `Result` واستعمل `?`.

> **قادم من لغة أخرى؟.**
>
> - **JavaScript وPython وJava وC#‎:** تطير الاستثناءات (exceptions) عبر مكدس الاستدعاءات، وفي Python
>   وJavaScript وC#‎ لا ينبهك توقيع الدالة. (الاستثناءات المفحوصة في Java تنبّه، لكن بعضها فقط.) في
>   Rust احتمال الفشل مكتوب في نوع القيمة المعادة، و `?` طريقة ظاهرة، من حرف واحد، لتمريره إلى
>   الأعلى.
> - **Go:** `Result` و `?` هما فكرة `val, err := ...; if err != nil { return err }` نفسها، مع فحص
>   مدمج في النوع.
> - **C:** لا مزيد من رموز الإرجاع `-1` التي لا يفحصها أحد. و `Result` الذي يُتجاهل يعطي تحذيرًا من
>   المترجم.

## رتّب الأسطر

> **رتّب الأسطر.**
>
> تقرأ هذه الدالة رقمًا من نص وتضاعفه، أو تعيد خطأ التحليل. رتّب الأسطر.
>
> ``` text
>     Ok(n * 2)
> }
> use std::num::ParseIntError;
>     let n: i32 = text.parse()?;
> fn double(text: &str) -> Result<i32, ParseIntError> {
> fn main() {
> }
>     println!("{:?}", double("21"));
> ```

## جرّبه

> **جرّبه.**
>
> 1.  في `parse_age`، أضف قاعدة ثانية: العمر الأقل من 1 خطأ أيضًا.
> 2.  في `sum_numbers`، أضف رقمًا أكبر من أن يتسع له `i32`، مثل `99999999999`، واقرأ الخطأ. هل هو من
>     النوع نفسه مثل `InvalidDigit`؟
> 3.  استبدل `?` بالاستدعاء `.unwrap()` في `sum_numbers` واستدعِها مع `"1, x"`. ما الذي يتغير؟
> 4.  اجعل `main` تعيد `Result<(), Box<dyn Error>>` واستعمل `?` في أحد الاستدعاءات.

## اصنعه

> **اصنعه.**
>
> اكتب `fn divide(a: f64, b: f64) -> Result<f64, String>` تعيد خطأً عندما يكون `b` صفرًا. استدعِها مع
> عدة أزواج من القيم، واطبع كل جواب أو رسالة.
>
> ثم اكتب `fn average(numbers: &[f64]) -> Result<f64, String>` تعيد خطأً إذا كانت الشريحة فارغة، وإلا
> فتعيد المتوسط. تلميح: `numbers.iter().sum::<f64>()`.

## اختبر نفسك

> **اختبر نفسك.**
>
> 1.  ما الفرق بين التوقف الطارئ و `Result`؟ اذكر مثالًا على كل منهما.
> 2.  ما الحالتان في `Result<T, E>`؟
> 3.  ماذا يفعل `?` عند `Err`؟ وعند `Ok`؟
> 4.  لماذا يرفض المترجم `?` داخل دالة `main` لا تعيد شيئًا؟
> 5.  اذكر موضعًا يكون فيه `unwrap` مقبولًا وموضعًا لا يكون فيه كذلك.
> 6.  *من [الفصل 7](07-enums-and-match.md):* ما الفرق بين `Option` و `Result`؟
> 7.  *من [الفصل 8](08-collections.md):* ماذا تعيد `v.get(99)` لقائمة قصيرة؟
>
> [الإجابات في آخر الكتاب.](answers.md#answers-09-errors)

> **ملخص.**
>
> - التوقف الطارئ للعلل. و `Result<T, E>` لحالات الفشل التي تتوقعها.
> - يعالج `match` الحالتين `Ok` و `Err`. ويمرّر `?` الحالة `Err` إلى المستدعي ويستخرج القيمة من `Ok`.
> - الدالة التي تستعمل `?` يجب أن تعيد هي نفسها `Result`. وفي `main` استعمل
>   `Result<(), Box<dyn Error>>`.
> - `unwrap` و `expect` تسببان توقفًا طارئًا. احتفظ بهما للاختبارات والتجارب والحالات المستحيلة.
