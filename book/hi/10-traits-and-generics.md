<!-- i18n: source=35654892 status=draft -->

# ट्रेट और जेनेरिक, धीरे-धीरे

<div class="lede">

अब तक हर फ़ंक्शन एक ख़ास टाइप के साथ काम करता रहा है। अक्सर आप चाहते हैं कि वही कोड कई टाइप के लिए चले: ऐसी किसी
भी सूची में सबसे बड़ा मान ढूंढना जिसके मानों की आपस में तुलना हो सकती है, या ऐसी हर चीज़ को छापना जो अपना नाम बता
सकती है। Rust यह काम जेनेरिक और ट्रेट से करता है। यहां हम सिर्फ़ पहला, आसान क़दम उठाएंगे।

</div>

> **आप क्या सीखेंगे.**
>
> - जेनेरिक (generic) फ़ंक्शन क्या होता है, और `T` का मतलब क्या है।
> - ट्रेट (trait) क्या है, और अपने टाइप के लिए उसे इम्प्लीमेंट कैसे करें।
> - ट्रेट बाउंड (trait bound) से “ऐसा कोई भी टाइप जो यह कर सके” कैसे कहें।
> - वे ट्रेट जो आप हर समय इस्तेमाल करेंगे: `Debug`, `Display`, `Clone`, `PartialEq`।
> - कंपाइलर जब *लाइफ़टाइम* (lifetime) की बात करता है तो उसका क्या मतलब है, और फ़िलहाल उसका क्या करें।

## आप जेनेरिक पहले ही इस्तेमाल कर चुके हैं

पीछे मुड़कर देखें: `Vec<i32>`, `Option<String>`, `HashMap<&str, u32>`। कोण कोष्ठक (`<>`) के अंदर का हिस्सा एक
*टाइप पैरामीटर* (type parameter) है। `Vec<T>` एक ऐसी परिभाषा है जो किसी भी `T` के लिए चलती है। यही
**जेनेरिक** टाइप है।

आप जेनेरिक फ़ंक्शन भी लिख सकते हैं। शुरुआत ऐसे फ़ंक्शन से करें जो सूची में सबसे बड़ी संख्या ढूंढता है, सिर्फ़ `i32` के लिए:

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

**आउटपुट**

``` text
9
```

इसे हर टाइप के लिए चलाने के लिए `i32` की जगह एक टाइप पैरामीटर `T` रखें:

> **पहले अनुमान लगाएं.**
>
> हमने `i32` को `T` कर दिया और कुछ नहीं बदला। क्या यह कंपाइल होगा? ऐसे दो मानों की तुलना में क्या गड़बड़ हो सकती
> है जिनका टाइप पता ही नहीं?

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

**कंपाइलर क्या कहता है**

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

`T` *कोई भी* टाइप हो सकता है, और हर टाइप की `>` से तुलना नहीं हो सकती। जो टाइप “कुछ भी” हो सकता है, वह कुछ
नहीं कर सकता, जब तक आप यह न बता दें कि उसे क्या करना आना चाहिए। कंपाइलर की `help:` वाली पंक्ति ठीक यही तरीक़ा
दिखाती है: **`T` पर एक ट्रेट की शर्त लगाएं**।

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

**आउटपुट**

``` text
9
1.5
zebra
```

अब एक ही फ़ंक्शन पूर्णांक, फ़्लोट (दशमलव वाली संख्या) और टेक्स्ट, तीनों के लिए चलता है। `T: PartialOrd` को ऐसे पढ़ें:
“कोई भी टाइप `T` जिसकी क्रम में तुलना हो सके”। यह शर्त ही **ट्रेट बाउंड** (trait bound) है।

## ट्रेट: साझा व्यवहार

**ट्रेट** उन कामों की सूची है जो कोई टाइप कर सकता है। यह एक वादा है: *जो भी टाइप इस ट्रेट को इम्प्लीमेंट करता है,
उसके पास ये मेथड होंगे।* अगर आप Java, C# या TypeScript के इंटरफ़ेस जानते हैं, तो ट्रेट उनके बहुत क़रीब है।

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

**आउटपुट**

``` text
Woof!
Tom says meow
```

`trait Speak { ... }` मेथड का सिग्नेचर बताता है। `impl Speak for Dog { ... }` कहता है “`Dog` यह वादा
निभाता है” और मेथड की बॉडी देता है। एक टाइप कई ट्रेट इम्प्लीमेंट कर सकता है।

अब ऐसा फ़ंक्शन लिखें जो `Speak` को इम्प्लीमेंट करने वाला **कोई भी** टाइप ले सके:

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

**आउटपुट**

``` text
Listen: Woof!
Listen: Beep.
Beep. Beep.
```

`&impl Speak` और `<T: Speak>` का मतलब एक ही है। पहला छोटा है, और दूसरा ज़्यादा लचीला। Rust हर उस टाइप के
लिए, जिसे आप सचमुच इस्तेमाल करते हैं, अलग से तैयार किया हुआ मशीन कोड बना देता है। इसलिए रनटाइम पर कोई खोज नहीं
करनी पड़ती, और रफ़्तार उतनी ही रहती है जितनी हर टाइप के लिए हाथ से लिखे फ़ंक्शन की होती। इसकी क़ीमत बिल्ड के समय
चुकानी पड़ती है: कंपाइल करने के लिए ज़्यादा कोड और बड़ा प्रोग्राम। (Rust में रनटाइम पर तय करने का तरीक़ा भी है। वह
बाद के लिए है।)

ट्रेट में एक *डिफ़ॉल्ट* मेथड भी हो सकता है, जिसे टाइप जैसा है वैसा इस्तेमाल कर सकते हैं या बदल सकते हैं:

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

**आउटपुट**

``` text
Hello, Ada!
```

## वे ट्रेट जो आप रोज़ इस्तेमाल करेंगे

स्टैंडर्ड लाइब्रेरी में कई ट्रेट हैं। कुछ लगभग हर प्रोग्राम में दिखते हैं।

| ट्रेट          | यह आपको क्या देता है                       | इसे कैसे पाएं                          |
|--------------|-----------------------------------------|------------------------------------|
| `Debug`      | `{:?}` से छापना                          | `#[derive(Debug)]`                 |
| `Clone`      | `.clone()`                              | `#[derive(Clone)]`                 |
| `Copy`       | मूव की जगह कॉपी (छोटे, सिर्फ़ स्टैक वाले टाइप) | `#[derive(Clone, Copy)]`           |
| `PartialEq`  | `==` और `!=`                            | `#[derive(PartialEq)]`             |
| `PartialOrd` | `<`, `>` वग़ैरह                           | `#[derive(PartialEq, PartialOrd)]` |
| `Display`    | `{}` से छापना                            | आप इसे ख़ुद लिखते हैं                    |

`derive` कंपाइलर से कहता है कि इम्प्लीमेंटेशन वह आपके लिए लिख दे। यहां कई डेराइव किए हुए ट्रेट वाला एक टाइप है:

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

**आउटपुट**

``` text
Point { x: 1, y: 2 } Point { x: 1, y: 2 }
equal? true
moved? no: Point is Copy, so a is still usable: 1
```

क्योंकि `Point` `Copy` है, `let b = a;` मूव नहीं करता, कॉपी करता है ([अध्याय 4](04-ownership.md) से तुलना
करें)।

`Display` को डेराइव नहीं किया जा सकता, क्योंकि आपका टाइप कैसा दिखे, यह सिर्फ़ आप जानते हैं। इसके बिना
`println!("{}", p)` त्रुटि देता है:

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

**कंपाइलर क्या कहता है**

``` text
error[E0277]: `Point` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:20
  |
8 |     println!("{}", p);
  |               --   ^ `Point` cannot be formatted with the default formatter
```

तो इसे लिखें:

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

**आउटपुट**

``` text
(1, 2)
(1, 2)
```

`fmt` का ढांचा हमेशा एक जैसा रहता है: आप `write!` से `f` में लिखते हैं। ऊपर से एक फ़ायदा: जो भी टाइप `Display`
को इम्प्लीमेंट करता है, उसे `.to_string()` मुफ़्त में मिल जाता है।

> **किसी दूसरी भाषा से आ रहे हैं?.**
>
> - **Java, C#, TypeScript:** ट्रेट इंटरफ़ेस जैसा है। फ़र्क़: टाइप को ट्रेट एक अलग `impl` ब्लॉक से मिलता है, और आप
>   अपना ट्रेट स्टैंडर्ड लाइब्रेरी के किसी टाइप के लिए भी इम्प्लीमेंट कर सकते हैं।
> - **Python:** ट्रेट प्रोटोकॉल या ऐब्स्ट्रैक्ट बेस क्लास जैसा है। `Display` यानी `__str__`, `Debug` यानी
>   `__repr__`, `PartialEq` यानी `__eq__`।
> - **C++:** जेनेरिक टेम्पलेट जैसे हैं, पर एक फ़र्क़ के साथ: ट्रेट बाउंड फ़ंक्शन लिखते समय जांचा जाता है, हर इस्तेमाल पर
>   नहीं, इसलिए त्रुटि संदेश छोटे होते हैं। (C++20 के कॉन्सेप्ट कुछ ऐसा ही करते हैं।)
> - **Go:** इंटरफ़ेस जैसा, पर टाइप साफ़ बताता है कि वह कौन-से ट्रेट इम्प्लीमेंट करता है।

## लाइफ़टाइम पर पहली नज़र

आपको जल्द ही *लाइफ़टाइम* के बारे में एक त्रुटि मिलेगी। बेहतर है कि उसे यहां शांति से समझ लें, बजाय इसके कि बाद में
जल्दबाज़ी में उससे टकराएं।

> **बाद के लिए.**
>
> लाइफ़टाइम एक बड़ा विषय है, और इस किताब को इस पन्ने से ज़्यादा की ज़रूरत नहीं है। शुरुआती दौर में आपको इन्हें शायद ही
> कभी लिखना पड़ेगा।

यहां एक फ़ंक्शन है जो दो स्ट्रिंग में से लंबी वाली लौटाता है:

**src/main.rs**

``` rust
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**कंपाइलर क्या कहता है**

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

फ़ंक्शन एक रेफ़रेंस लौटाता है। रेफ़रेंस को ऐसी चीज़ की ओर इशारा करना चाहिए जो काफ़ी देर तक जीवित रहे ([अध्याय
5](05-borrowing.md))। कंपाइलर को जानना है: जवाब `a` से उधार लिया गया है, या `b` से? आप यह उसे एक
**लाइफ़टाइम नाम** से बताते हैं, जो `'a` की तरह लिखा जाता है। इसका मतलब है: “नतीजा उन इनपुट से ज़्यादा देर जीवित
नहीं रहता जिनसे वह आया है।”

**src/main.rs**

``` rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**आउटपुट**

``` text
hello
```

लाइफ़टाइम यह है कि कोई रेफ़रेंस कितनी देर तक मान्य रहता है, और `'a` बस उसका नाम है। सिग्नेचर में यह एक लेबल है जो
अंदर आने वाले रेफ़रेंस को बाहर जाने वाले रेफ़रेंस से जोड़ता है। यह किसी चीज़ के जीवित रहने की अवधि नहीं बदलता। यह सिर्फ़
कंपाइलर को बताता है कि वे आपस में कैसे जुड़े हैं, ताकि वह आपका कोड जांच सके। जब कंपाइलर इसे मांगे, तो वही लेबल जोड़ दें जो
वह सुझाता है, जैसा ऊपर किया गया। अगर किसी फ़ंक्शन के इनपुट में ठीक एक रेफ़रेंस है (या वह `&self` लेने वाला मेथड है), तो
कंपाइलर लेबल ख़ुद भर देता है। इसीलिए [अध्याय 5](05-borrowing.md) का `first_word(s: &str) -> &str` इसके बिना
कंपाइल हो गया था।

## पंक्तियों को सही क्रम में लगाएं

> **पंक्तियों को सही क्रम में लगाएं.**
>
> यह प्रोग्राम एक ट्रेट `Area` बनाता है, उसे `Square` के लिए इम्प्लीमेंट करता है और क्षेत्रफल छापता है। पंक्तियों को
> सही क्रम में लगाएं।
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

## आज़माकर देखें

> **आज़माकर देखें.**
>
> 1.  तीसरा टाइप जोड़ें जो `Speak` को इम्प्लीमेंट करे, और उस पर `announce` चलाएं।
> 2.  `Robot` में `#[derive(Debug)]` जोड़ें और उसे `{:?}` से छापें।
> 3.  `Point` को ऐसे बदलें कि `a == b` `false` हो, फिर `PartialOrd` डेराइव करें और `a < b` आज़माएं।
> 4.  `longest` से `<'a>` हटाएं और त्रुटि दोबारा पढ़ें। अब `help:` क्या कहता है?

## ख़ुद बनाएं

> **ख़ुद बनाएं.**
>
> एक ट्रेट `Shape` लिखें जिसमें एक मेथड `fn area(&self) -> f64` और एक मेथड `fn name(&self) -> String` हो। इसे
> `Circle { radius: f64 }` और `Rect { w: f64, h: f64 }` के लिए इम्प्लीमेंट करें। एक जेनेरिक फ़ंक्शन
> `fn describe<T: Shape>(shape: &T) -> String` लिखें जो `circle: 78.5` जैसा टेक्स्ट लौटाए।

## ख़ुद को परखें

> **ख़ुद को परखें.**
>
> 1.  `fn largest<T: PartialOrd>` में `T` किसके लिए है? `: PartialOrd` क्या जोड़ता है?
> 2.  ट्रेट क्या है, एक वाक्य में?
> 3.  `Debug` और `Display` में क्या फ़र्क़ है? इनमें से किसे डेराइव किया जा सकता है?
> 4.  `#[derive(Clone, Copy)]` किसी स्ट्रक्ट के बारे में क्या बदलता है?
> 5.  `'a` जैसा लाइफ़टाइम कंपाइलर को क्या बताता है?
> 6.  *[अध्याय 7](07-enums-and-match.md) से:* `Option<T>` क्या है?
> 7.  *[अध्याय 4](04-ownership.md) से:* मूव और कॉपी में क्या फ़र्क़ है?
>
> [उत्तर किताब के अंत में हैं।](answers.md#answers-10-traits-and-generics)

> **सारांश.**
>
> - जेनेरिक फ़ंक्शन या टाइप कई टाइप के साथ काम करने के लिए `T` जैसा टाइप पैरामीटर इस्तेमाल करता है।
> - ट्रेट उन मेथड का समूह है जो कोई टाइप देने का वादा करता है। `impl Trait for Type` वह वादा निभाता है।
> - ट्रेट बाउंड (`T: Speak` या `&impl Speak`) बताता है कि जेनेरिक टाइप को क्या करना आना चाहिए।
> - `derive` आम ट्रेट आपके लिए लिख देता है। `Display` आप ख़ुद लिखते हैं।
> - `'a` जैसा लाइफ़टाइम लेबल अंदर आने वाले रेफ़रेंस को बाहर जाने वाले रेफ़रेंस से जोड़ता है।
