<!-- i18n: source=c739cd00 status=draft -->

# स्ट्रक्ट और मेथड

<div class="lede">

ज़्यादातर प्रोग्रामों के लिए संख्याएं और टेक्स्ट काफ़ी नहीं होते। बैंक खाते का एक खाताधारक और एक बैलेंस होता है। किताब का
एक शीर्षक और पन्नों की एक गिनती होती है। *स्ट्रक्ट* (struct) आपको संबंधित मानों को एक नाम के नीचे समूहित करने और
उसे व्यवहार देने देता है।

</div>

> **आप क्या सीखेंगे.**
>
> - स्ट्रक्ट कैसे परिभाषित करें और उसके मान कैसे बनाएं।
> - डीबगिंग के लिए स्ट्रक्ट को कैसे छापें।
> - `impl` से मेथड (method) और असोसिएटेड फ़ंक्शन (associated function) कैसे जोड़ें।
> - `&self`, `&mut self` और `self` का ओनरशिप और उधार से क्या संबंध है।

## डेटा को स्ट्रक्ट में समूहित करना

**स्ट्रक्ट** एक ऐसा टाइप है जिसे आप ख़ुद डिज़ाइन करते हैं। आप उसके **फ़ील्ड** (field) सूचीबद्ध करते हैं, हर एक का एक
नाम और एक टाइप होता है।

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

**आउटपुट**

``` text
The Rust Programming Language has 560 pages
finished? false
```

आप स्ट्रक्ट का नाम लिखकर और हर फ़ील्ड को एक मान देकर, किसी भी क्रम में, एक मान बनाते हैं। फ़ील्ड तक आप डॉट से पहुंचते
हैं।

किसी फ़ील्ड को बदलने के लिए पूरा चर `mut` होना चाहिए। Rust अलग-अलग फ़ील्ड को बदले जा सकने वाला चिह्नित करने नहीं
देता।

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

**आउटपुट**

``` text
Dune (412 pages) finished: true
```

जब किसी चर का नाम किसी फ़ील्ड के नाम जैसा हो, तो आप नाम सिर्फ़ एक बार लिख सकते हैं। इसे *फ़ील्ड इनिट शॉर्टहैंड*
(field init shorthand) कहते हैं:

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

**आउटपुट**

``` text
(3, 4)
```

### स्ट्रक्ट अपने फ़ील्ड का ओनर है

स्ट्रक्ट अपने भीतर के मानों का *ओनर* (owner) है। ऊपर का `Book` अपनी `title` स्ट्रिंग का ओनर है। जब `Book` ड्रॉप
होता है, तो उसकी `title` भी उसके साथ ड्रॉप हो जाती है। [अध्याय 4](04-ownership.md) के सारे नियम यहां लागू होते
हैं: स्ट्रक्ट को मूव करने पर उसके भीतर का सब कुछ मूव होता है, और स्ट्रक्ट सिर्फ़ तब `Copy` होता है जब आप ऐसा मांगें और
उसका हर फ़ील्ड `Copy` हो।

## स्ट्रक्ट को छापना

अगर आप `println!("{}", book)` आज़माएंगे, तो वह कंपाइल नहीं होगा, क्योंकि Rust को नहीं पता कि आप `Book` को
कैसा दिखाना चाहते हैं। डीबगिंग के लिए, स्ट्रक्ट के ऊपर एक पंक्ति जोड़ें: `#[derive(Debug)]`। यह कंपाइलर से कहती है कि
वह आपके लिए कोड लिख दे। फिर `{:?}` का इस्तेमाल करें, या कई पंक्तियों में फैले रूप के लिए `{:#?}` का।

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

**आउटपुट**

``` text
Book { title: "Dune", pages: 412 }
Book {
    title: "Dune",
    pages: 412,
}
Dune / 412
```

## मेथड

**मेथड** वह फ़ंक्शन है जो किसी स्ट्रक्ट का हिस्सा होता है। आप मेथड `impl` ब्लॉक (*implementation* का संक्षिप्त रूप)
के अंदर लिखते हैं। मेथड का पहला पैरामीटर हमेशा `self` होता है, जो उस मान को दर्शाता है जिस पर मेथड कॉल किया गया
है।

> **पहले अनुमान लगाएं.**
>
> इस कोड में `area` नाम का एक मेथड है। चलाने से पहले अनुमान लगाएं कि यह क्या छापता है। `self` के तीनों रूपों को देखें।
> आपके अनुसार हर एक का क्या मतलब है?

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

**आउटपुट**

``` text
area = 1500
can hold small? true
after grow: 35 x 55
```

आप मेथड को डॉट से कॉल करते हैं: `big.area()`। Rust `big` को आपके लिए `self` के रूप में पास कर देता है। `self` के
तीन रूप ओनरशिप के नियम ही हैं, बस एक नए आकार में:

| लिखा जाता है | मतलब                              | अध्याय |
|-------------|-----------------------------------|-------|
| `&self`     | मान को **पढ़ने** के लिए उधार लें।      | 5     |
| `&mut self` | मान को **बदलने** के लिए उधार लें।     | 5     |
| `self`      | मान को **ले लें**। कॉलर उसे खो देता है। | 4     |

ज़्यादातर मेथड `&self` का इस्तेमाल करते हैं। जब मेथड मान को बदलता है तब `&mut self` का इस्तेमाल करें, और `self` का
कम ही: उदाहरण के लिए तब, जब कोई मेथड किसी मान को किसी दूसरी चीज़ में बदल देता है।

## असोसिएटेड फ़ंक्शन

`impl` ब्लॉक में जिस फ़ंक्शन में `self` **नहीं** होता, वह *असोसिएटेड फ़ंक्शन* कहलाता है। आप उसे `::` और टाइप के नाम
से कॉल करते हैं। आम उदाहरण वह फ़ंक्शन है जो कोई मान बनाता है, जिसका नाम अक्सर `new` होता है। आप एक का इस्तेमाल कर
चुके हैं: `String::from`।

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

**आउटपुट**

``` text
Rectangle { width: 3, height: 4 } Rectangle { width: 5, height: 5 }
3 x 5
```

आप जितने चाहें उतने `impl` ब्लॉक रख सकते हैं। वे संबंधित फ़ंक्शन को एक जगह समूहित करने के काम आते हैं।

> **किसी दूसरी भाषा से आ रहे हैं?.**
>
> - **Python:** `&self` कुछ-कुछ `self` जैसा है, पर Rust यह भी चिह्नित करता है कि मेथड उसे पढ़ता है, बदलता है या
>   कंज़्यूम करता है। `__init__` जैसा कुछ नहीं है: स्ट्रक्ट अपने फ़ील्ड के साथ बनता है, और `new` बस एक परंपरा है।
> - **JavaScript और Java:** Rust में न क्लास हैं, न इनहेरिटेंस। स्ट्रक्ट डेटा रखता है, और `impl` मेथड जोड़ता है।
>   अलग-अलग टाइपों के बीच व्यवहार साझा करने के लिए आप [अध्याय 10](10-traits-and-generics.md) में *ट्रेट* का
>   इस्तेमाल करेंगे।
> - **C और C++:** स्ट्रक्ट C के स्ट्रक्ट जैसा है, और `impl` मेंबर फ़ंक्शन जैसा। कोई छिपा पॉइंटर नहीं है: `&self` साफ़
>   लिखा होता है।

## टपल स्ट्रक्ट

स्ट्रक्ट के फ़ील्ड बिना नाम के भी हो सकते हैं। यह तब काम का है जब पूरी चीज़ का नाम उपयोगी हो पर हिस्सों के नाम नहीं।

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

**आउटपुट**

``` text
2.5 m
rgb(255, 165, 0)
```

`Meters` और सादा `f64` अलग-अलग टाइप हैं, इसलिए जहां दूरी की उम्मीद हो वहां आप सीधी संख्या पास नहीं कर सकते।

## पंक्तियों को सही क्रम में लगाएं

> **पंक्तियों को सही क्रम में लगाएं.**
>
> यह प्रोग्राम `increment` मेथड वाला एक `Counter` परिभाषित करता है, फिर उसका इस्तेमाल करता है। पंक्तियों को
> सही क्रम में लगाएं।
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

## आज़माकर देखें

> **आज़माकर देखें.**
>
> 1.  `Book` में `#[derive(Debug)]` जोड़ें और उसे `{:#?}` से छापें।
> 2.  `Book` में `fn is_long(&self) -> bool` मेथड जोड़ें, जो 500 से ज़्यादा पन्नों पर `true` लौटाए।
> 3.  `grow` को `&mut self` की जगह `&self` लेने दें और त्रुटि पढ़ें।
> 4.  `Book` में `fn finish(&mut self)` जोड़ें, जो `finished` को `true` कर दे।

## ख़ुद बनाएं

> **ख़ुद बनाएं.**
>
> `owner: String` और `balance: i64` वाला `BankAccount` स्ट्रक्ट बनाएं।
>
> - `BankAccount::new(owner: &str) -> BankAccount` बैलेंस `0` से शुरू करता है। (`owner.to_string()` का
>   इस्तेमाल करें।)
> - `deposit(&mut self, amount: i64)` बैलेंस में रकम जोड़ता है।
> - `withdraw(&mut self, amount: i64) -> bool` रकम घटाता है और `true` तभी लौटाता है जब पर्याप्त पैसे हों।
>   नहीं तो वह कुछ नहीं बदलता और `false` लौटाता है।
> - `describe(&self) -> String` `Ada: 80` जैसा टेक्स्ट लौटाता है। (`format!("{}: {}", ...)` का इस्तेमाल करें,
>   जो `println!` की तरह काम करता है पर `String` लौटाता है।)
>
> एक खाता बनाएं, उसमें कुछ रकम जमा करें, एक ऐसी निकासी करें जो विफल हो, और नतीजे छापें।

## ख़ुद को परखें

> **ख़ुद को परखें.**
>
> 1.  मेथड और असोसिएटेड फ़ंक्शन में क्या अंतर है?
> 2.  पहले पैरामीटर के तीन रूप कौन-से हैं, और हर एक का ओनरशिप के लिए क्या मतलब है?
> 3.  `{:?}` काम करे, इसके लिए आप स्ट्रक्ट के ऊपर क्या जोड़ते हैं?
> 4.  क्या आप स्ट्रक्ट के सिर्फ़ एक फ़ील्ड को बदले जा सकने वाला बना सकते हैं?
> 5.  *[अध्याय 5](05-borrowing.md) से:* अगर `big` सादे `let` से बना हो, तो आप `big.grow(5)` कॉल क्यों नहीं
>     कर सकते?
> 6.  *[अध्याय 4](04-ownership.md) से:* अगर कोई फ़ंक्शन `book: Book` को सीधे मान के रूप में लेता है, तो आपके चर
>     का क्या होता है?
>
> [उत्तर किताब के अंत में हैं।](answers.md#answers-06-structs-and-methods)

> **सारांश.**
>
> - स्ट्रक्ट नाम वाले फ़ील्ड को एक टाइप में समूहित करता है। वह अपने भीतर की चीज़ों का ओनर है।
> - `#[derive(Debug)]` आपको उसे `{:?}` और `{:#?}` से छापने देता है।
> - मेथड `impl` ब्लॉक में रहते हैं। `&self` पढ़ता है, `&mut self` बदलता है, `self` कंज़्यूम करता है।
> - `self` के बिना वाले फ़ंक्शन, जैसे `new`, `::` से कॉल होते हैं।
