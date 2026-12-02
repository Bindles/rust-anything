<!-- i18n: source=ab0214e4 status=draft -->

# مشروع: عدّاد الكلمات

<div class="lede">

صرت تعرف من Rust ما يكفي لبناء أداة حقيقية. في هذا الفصل نكتب `wordfreq`: برنامجًا يعمل من سطر
الأوامر، يقرأ ملفًا نصيًا ويطبع أكثر كلماته تكرارًا. نبنيه على خطوات صغيرة، ونختبره، ونستعمل فيه تقريبًا
كل فكرة مرّت في الكتاب.

</div>

> **ما الذي ستتعلمه.**
>
> - كيف تخطط لبرنامج على شكل قطع صغيرة يمكن اختبارها.
> - كيف تجمع `HashMap` و `Vec` والدوال المغلِقة (closures) و `Result` و `?` في برنامج واحد.
> - كيف تقرأ وسائط سطر الأوامر والملفات والإدخال القياسي (standard input).
> - كيف تختبر المنطق منفصلًا عن الإدخال والإخراج.

## ما الذي سنبنيه

**الطرفية**

``` bash
wordfreq story.txt 3
```

**المخرجات**

``` text
   8  the
   4  fox
   3  was
```

الوسيط الأول هو الملف، والثاني هو عدد الكلمات التي تريد عرضها. إذا لم تعطِ البرنامج ملفًا فإنه يقرأ من
الإدخال القياسي، فيعمل أيضًا داخل سلسلة أوامر (pipeline). وإذا لم تعطه عددًا فإنه يعرض خمس كلمات.

قبل أن تكتب أي شيفرة، قسّم العمل إلى قطع. هذه أهم عادة في البرمجة:

1.  **عدّ الكلمات** في نص. هذا لا يحتاج إلى ملفات، فاختباره سهل.
2.  **اختيار الأكثر تكرارًا** من هذه الأعداد.
3.  **الحصول على النص** من ملف أو من الإدخال القياسي.
4.  **طباعة النتيجة** والإبلاغ عن الأخطاء.

القطعتان الأوليان منطق خالص: نص يدخل وبيانات تخرج. أما الأخريان فتتعاملان مع العالم الخارجي. نبقيهما
منفصلتين حتى يمكن اختبار المنطق دون أي ملفات.

## الخطوة 1: عدّ الكلمات

ابدأ مشروعًا:

**الطرفية**

``` bash
cargo new wordfreq
cd wordfreq
```

افتح الملف `src/main.rs`. نحتاج إلى دالة تأخذ نصًا وتعيد جدول تجزئة (hash map) يربط كل كلمة بعدد مرات
ظهورها. ما الذي نعدّه كلمة؟ لنجعل الأمر بسيطًا: نقسم النص عند المسافات البيضاء، ونزيل علامات الترقيم
من الطرفين، ونتجاهل حالة الأحرف. وبذلك تصبح `The` و `the,` و `THE!` كلها `the`.

> **توقّع أولًا.**
>
> قبل أن تقرأ الشيفرة، فكّر: أي مجموعة (collection) من [الفصل 8](08-collections.md) تناسب مهمة «عدّ كم
> مرة ظهر كل شيء»؟ وأي طريقة فيها استعملناها لهذه المهمة نفسها؟

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let counts = count_words("The cat, the HAT. The end!");
    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    println!("{:?}", words);
}
```

**المخرجات**

``` text
[("cat", 1), ("end", 1), ("hat", 1), ("the", 3)]
```

اقرأ جسم الحلقة كأنه حكاية:

- `raw` قطعة نصية مثل `"HAT."`. هي `&str` مستعارة من `text`، فلم يُنسخ شيء بعد.
- `trim_matches(...)` تزيل محارف من الطرفين. الدالة المغلِقة `|c: char| !c.is_alphanumeric()` تعطي
  `true` لكل محرف ليس حرفًا ولا رقمًا، مثل علامات الترقيم ([الفصل 11](11-closures-and-iterators.md)).
- `.to_lowercase()` تنشئ `String` جديدة يملكها من يستدعيها. نحتاج إلى أن نملكها لأن الجدول سيخزّنها.
- `if word.is_empty() { continue; }` تتخطى «الكلمة» التي لم تكن إلا علامات ترقيم، مثل `...`.
- `*counts.entry(word).or_insert(0) += 1;` هو سطر العدّ الذي رأيناه في [الفصل 8](08-collections.md).
  هنا **تُنقل** `word` إلى الجدول. بعد هذا السطر لم تعد ملكنا ([الفصل 4](04-ownership.md)).

لاحظ أن الدالة تأخذ `&str` لا `String`. إنها تقرأ النص فقط، لذلك تستعير ([الفصل
5](05-borrowing.md)). ويمكن لمن يستدعيها أن يمرّر قيمة حرفية، أو `String` مستعارة بالعلامة `&`، أو
جزءًا منها.

## الخطوة 2: اختيار الأكثر تكرارًا

لا ترتيب في `HashMap`، لذلك نحوّل محتواها إلى `Vec` من الأزواج ونرتّب هذه القائمة. نريد أكبر عدد أولًا،
وعند تساوي العددين نرتّب الكلمات ترتيبًا أبجديًا من A إلى Z، حتى يكون الناتج هو نفسه في كل مرة.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() {
    let counts = count_words("b a b c a b");
    for (word, count) in top_n(counts, 2) {
        println!("{count:>4}  {word}");
    }
}
```

**المخرجات**

``` text
   3  b
   2  a
```

الدالة الجديدة هي `top_n`. لننظر في أجزائها.

- `counts: HashMap<...>` تأخذ الجدول **بالقيمة**. هذه الدالة آخر من يستعمل الجدول، فتأخذ ملكيته،
  وتنقل `into_iter()` الأزواج خارجه دون نسخ.
- `.sort_by(|a, b| ...)` ترتّب بدالة مغلِقة. التعبير `b.1.cmp(&a.1)` يقارن الأعداد مع وضع `b` أولًا،
  فينعكس الترتيب ويأتي أكبر عدد في البداية. أما `.then(...)` فلا تُستعمل إلا عند تساوي العددين،
  وحينها تقارن الكلمتين، `a` قبل `b`.
- `truncate(n)` تقصّ القائمة إلى `n` عنصرًا على الأكثر. وإذا كان فيها عناصر أقل فلا تفعل شيئًا.

الأزواج هي صفوف (tuples) من النوع `(String, usize)`. العنصر `.0` هو الكلمة و `.1` هو العدد ([الفصل
2](02-values-and-variables.md)).

## الخطوة 3: اختبار المنطق

الدالتان كلتاهما خالصتان (لا تقرآن ملفات ولا تطبعان)، وهذا يجعل اختبارهما سهلًا. نضيف وحدة اختبار في
أسفل الملف ([الفصل 12](12-modules-crates-tests.md)). كل اختبار يستدعي دالة بمدخل صغير ويتحقق من
الجواب.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

**الطرفية**

``` bash
cargo test
```

**المخرجات**

``` text
running 3 tests
test tests::counts_words_ignoring_case_and_punctuation ... ok
test tests::empty_text_has_no_words ... ok
test tests::top_n_sorts_by_count_then_name ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

كله أخضر. الاختبار الأوسط هو الأكثر إثارة للاهتمام: يتحقق من حالة يسهل نسيانها، وهي مدخل لا يحتوي
إلا علامات ترقيم. حين تجد علّة لاحقًا، اكتب اختبارًا كهذا أولًا.

## الخطوة 4: الملفات والوسائط والأخطاء

الآن نصل إلى العالم الخارجي. علينا أن نقرأ وسائط سطر الأوامر، ونأخذ النص من ملف أو من الإدخال
القياسي، ونبلغ عن المشكلات بلطف. كل واحد من هذه قد يفشل، لذلك نعيد `Result` من `main` ونستعمل `?`
([الفصل 9](09-errors.md)).

استبدل `main` بهذه:

**src/main.rs**

``` rust
fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}
```

اقرأها ببطء. فيها أشياء كثيرة تعرفها.

- `env::args()` تعطي مكرِّرًا على كلمات سطر الأوامر. أولاها اسم البرنامج نفسه، فيحذفه `.skip(1)`. و
  `args.next()` تأخذ التالية على شكل `Option<String>`: `Some` إن كتبها المستخدم، و `None` إن لم
  يكتبها.
- `match args.next() { Some(text) => text.parse()?, None => 5 }` تقرأ العدد الاختياري. إذا كتب
  المستخدم شيئًا ليس عددًا، تعيد `?` الخطأ من `main`. وإذا لم يكتب شيئًا فالقيمة الافتراضية 5.
- `match path { ... }` تختار مصدر النص. `fs::read_to_string(path)?` تقرأ ملفًا كاملًا في `String`،
  وتتولى `?` أمر الملف المفقود. وحين لا يوجد ملف، تقرأ `io::read_to_string(io::stdin())?` كل ما يصل
  عبر الأنبوب.
- حلقة `for` تطبع كل زوج. التنسيق `{count:>4}` يحاذي العدد إلى اليمين في أربعة أعمدة.
- `Ok(())` تقول: نجح كل شيء، ولا شيء نعيده.

أضف أسطر `use` في الأعلى، وهذا هو البرنامج كاملًا:

**src/main.rs**

``` rust
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs;
use std::io;

/// Counts how many times each word appears. Words are lower-cased and
/// stripped of punctuation at both ends.
fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// The `n` most common words, most common first. Ties are sorted A to Z.
fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

التعليقات `///` هي *تعليقات التوثيق* (doc comments): تصف العنصر الذي تحتها، ويمكن للأدوات أن تحوّلها
إلى وثائق.

## الخطوة 5: جرّبه

أنشئ ملفًا نصيًا صغيرًا باسم `story.txt` في مجلد المشروع:

``` text
The fox jumped over the fence. The dog, the cat and the fox were friends.
Was the fox quick? The fox was very quick, and the dog was not.
```

الآن شغّله مع عدد، ثم بدونه، ثم عبر أنبوب:

**الطرفية**

``` bash
cargo run -- story.txt 3
```

**المخرجات**

``` text
   8  the
   4  fox
   3  was
```

(العلامة `--` تخبر `cargo` أن ما بعدها يخص *برنامجك* أنت، لا `cargo`.)

**الطرفية**

``` bash
cargo run -- story.txt
```

**المخرجات**

``` text
   8  the
   4  fox
   3  was
   2  and
   2  dog
```

**الطرفية**

``` bash
echo "to be or not to be" | cargo run --
```

**المخرجات**

``` text
   2  be
   2  to
   1  not
   1  or
```

الكلمات المتساوية في العدد تُرتَّب أبجديًا من A إلى Z، لذلك تأتي `be` قبل `to`، وتأتي `not` قبل `or`.
وهذا هو السلوك الذي اختبرناه.

والآن انظر كيف يبدو الخطأ، مرة لعدد غير صالح ومرة لملف مفقود:

**الطرفية**

``` bash
cargo run -- story.txt abc
cargo run -- missing.txt
```

**المخرجات**

``` text
Error: ParseIntError { kind: InvalidDigit }
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

في الحالتين يفشل البرنامج فشلًا نظيفًا: رسالة ورمز خروج لا يساوي صفرًا، ولا يحدث أي توقف طارئ (panic).
الرسالتان ليستا لطيفتين كثيرًا، وهذا أول تحسين جيد تجريه بنفسك (انظر *اصنعه* أدناه).

## لمسات أخيرة

أداتان تجعلان شيفرتك تشبه شيفرة الجميع. شغّلهما قبل أن تشارك أي مشروع:

**الطرفية**

``` bash
cargo fmt
cargo clippy
```

`cargo fmt` تنسّق شيفرتك بالطريقة القياسية. و `cargo clippy` أداة فحص (linter): تقرأ شيفرتك وتقترح
تحسينات، وغالبًا مع شرح. البرنامج في هذا الفصل يجتازهما بلا أي رسالة.

عندما تريد برنامجًا أسرع لتشاركه مع الآخرين، ابنِه بوضع الإصدار:

**الطرفية**

``` bash
cargo build --release
```

تجد الناتج في `target/release/wordfreq`. يمكنك نسخ هذا الملف الواحد إلى حاسوب آخر من النوع نفسه
(النظام نفسه والمعالج نفسه)، دون تثبيت Rust عليه.

## انظر إلى ما استعملته

استعمل هذا البرنامج الصغير جزءًا كبيرًا من الكتاب:

| الفكرة                             | أين ظهرت                                         | الفصل |
|------------------------------------|--------------------------------------------------|-------|
| الدوال و `if` و `for` و `continue` | `count_words`                                    | 3     |
| الاستعارة بـ `&str`                | المعامل `text`                                   | 5     |
| الملكية والنقل                     | نقل `word` إلى الجدول، ونقل `counts` إلى `top_n` | 4     |
| الصفوف                             | `(String, usize)`                                | 2     |
| `HashMap` و `Vec` و `String`       | البيانات                                         | 8     |
| `Option` و `match`                 | الوسائط                                          | 7     |
| `Result` و `?` و `Box<dyn Error>`  | `main`                                           | 9     |
| الدوال المغلِقة، الترتيب            | `trim_matches` و `sort_by`                       | 11    |
| `mod tests` و `assert_eq!`         | الاختبارات                                       | 12    |

## اصنعه

> **اصنعه.**
>
> اختر واحدًا أو أكثر، ونفّذ كل واحد على حدة، وشغّل الاختبارات بعد كل واحد.
>
> 1.  **رسالة خطأ ألطف.** إذا تعذّر فتح الملف، اطبع `could not read 'missing.txt'` بدل الخطأ الخام.
>     (تلميح: استعمل `match` على `fs::read_to_string(&path)`، ثم `std::process::exit(1)` بعد الطباعة
>     على الخطأ القياسي بالماكرو `eprintln!`.)
> 2.  **حدّ أدنى للطول.** أضف وسيطًا ثالثًا هو أقل طول للكلمة، وتجاهل الكلمات الأقصر. اكتب اختبارًا
>     أولًا.
> 3.  **اعرض نسبة مئوية.** اطبع لكل كلمة أيضًا نسبتها المئوية من كل الكلمات. ستحتاج إلى المجموع.
> 4.  **أطول الكلمات.** أضف دالة `longest_words(counts, n)` واختبارًا لها.
> 5.  **بنية.** استبدل الصفوف بـ `struct WordCount { word: String, count: usize }` مع
>     `#[derive(Debug, PartialEq)]`. حدّث الاختبارات.

## اختبر نفسك

> **اختبر نفسك.**
>
> 1.  لماذا تُعدّ `count_words` دالة مناسبة للاختبار، مقارنةً بـ `main`؟
> 2.  لماذا تأخذ `count_words` النوع `&str` وليس `String`؟
> 3.  ماذا تفعل `.then(...)` داخل الدالة المغلِقة في `sort_by`؟
> 4.  ماذا يعني `Ok(())` في نهاية `main`؟
> 5.  ماذا يحدث إذا مرّر المستخدم ملفًا غير موجود؟ وأي سطر يحسم ذلك؟
> 6.  *من [الفصل 5](05-borrowing.md):* ماذا يعني أن تستعير دالة قيمة؟
> 7.  *من [الفصل 4](04-ownership.md):* بعد `*counts.entry(word).or_insert(0) += 1;`، هل ما زال
>     بإمكانك استعمال `word`؟ ولماذا؟
>
> [الإجابات في آخر الكتاب.](answers.md#answers-13-project-wordfreq)

> **ملخص.**
>
> - قسّم البرنامج إلى منطق خالص (سهل الاختبار) وإدخال وإخراج (اجعله رقيقًا).
> - خطط على خطوات صغيرة، وشغّل الشيفرة بعد كل خطوة.
> - يمكن أن تعيد `main` النوع `Result<(), Box<dyn Error>>` ليعمل `?` مع الملفات والأعداد.
> - الاختبارات تحمي المنطق. و `cargo fmt` و `cargo clippy` تبقيان الشيفرة مرتبة.
> - صرت تعرف جوهر Rust. وتعطيك الملاحق دليلًا ميدانيًا وورقة مرجعية ومسردًا وخطوات تالية.
