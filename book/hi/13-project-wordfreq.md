<!-- i18n: source=ab0214e4 status=draft -->

# प्रोजेक्ट: शब्द गिनने वाला प्रोग्राम

<div class="lede">

अब आप Rust इतनी जानते हैं कि एक असली औज़ार बना सकें। इस अध्याय में हम `wordfreq` लिखेंगे: एक कमांड-लाइन प्रोग्राम
जो टेक्स्ट फ़ाइल पढ़ता है और उसके सबसे आम शब्द दिखाता है। हम इसे छोटे-छोटे क़दमों में बनाएंगे, इसका टेस्ट लिखेंगे, और किताब
का लगभग हर विचार इस्तेमाल करेंगे।

</div>

> **आप क्या सीखेंगे.**
>
> - किसी प्रोग्राम की योजना छोटे, परखे जा सकने वाले टुकड़ों में कैसे बनाएं।
> - `HashMap`, `Vec`, क्लोज़र, `Result` और `?` को एक ही प्रोग्राम में कैसे जोड़ें।
> - कमांड-लाइन आर्ग्युमेंट, फ़ाइलें और स्टैंडर्ड इनपुट कैसे पढ़ें।
> - लॉजिक को इनपुट और आउटपुट से अलग रखकर उसका टेस्ट कैसे करें।

## हम क्या बना रहे हैं

**टर्मिनल**

``` bash
wordfreq story.txt 3
```

**आउटपुट**

``` text
   8  the
   4  fox
   3  was
```

पहला आर्ग्युमेंट एक फ़ाइल है, और दूसरा बताता है कि कितने शब्द दिखाने हैं। फ़ाइल न दें तो प्रोग्राम स्टैंडर्ड इनपुट (standard
input) से पढ़ता है, इसलिए वह पाइपलाइन (pipeline) में भी काम करता है। गिनती न दें तो वह पांच शब्द दिखाता है।

कोई कोड लिखने से पहले काम को टुकड़ों में बांट लें। प्रोग्रामिंग की यह सबसे ज़रूरी आदत है:

1.  टेक्स्ट में **शब्द गिनें**। इसके लिए फ़ाइलें नहीं चाहिए, इसलिए इसे परखना आसान है।
2.  गिनतियों में से **सबसे ऊपर के कुछ शब्द चुनें**।
3.  फ़ाइल या स्टैंडर्ड इनपुट से **टेक्स्ट लें**।
4.  नतीजा **छापें**, और त्रुटियां बताएं।

पहले दो टुकड़े शुद्ध लॉजिक हैं: टेक्स्ट अंदर, डेटा बाहर। बाक़ी बाहरी दुनिया को छूते हैं। हम इन्हें अलग रखते हैं, ताकि लॉजिक
का टेस्ट बिना किसी फ़ाइल के हो सके।

## क़दम 1: शब्द गिनें

एक प्रोजेक्ट शुरू करें:

**टर्मिनल**

``` bash
cargo new wordfreq
cd wordfreq
```

`src/main.rs` खोलें। हमें एक ऐसा फ़ंक्शन चाहिए जो टेक्स्ट ले और हर शब्द से उसकी गिनती तक का मैप लौटाए। “शब्द” किसे
माना जाए? इसे सरल रखें: ख़ाली जगह (whitespace) पर तोड़ें, दोनों सिरों से विराम-चिह्न हटाएं, और अक्षरों का बड़ा-छोटा
होना अनदेखा करें। इस तरह `The`, `the,` और `THE!` सब `the` बन जाते हैं।

> **पहले अनुमान लगाएं.**
>
> कोड पढ़ने से पहले सोचें: “हर चीज़ कितनी बार आई, यह गिनना” के लिए [अध्याय 8](08-collections.md) का कौन-सा
> कलेक्शन ठीक है? उसी काम के लिए हमने उसका कौन-सा मेथड इस्तेमाल किया था?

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

**आउटपुट**

``` text
[("cat", 1), ("end", 1), ("hat", 1), ("the", 3)]
```

लूप की बॉडी को एक कहानी की तरह पढ़ें:

- `raw` टेक्स्ट का एक टुकड़ा है, जैसे `"HAT."`। यह `text` से उधार लिया गया `&str` है, इसलिए अभी कुछ कॉपी नहीं
  हुआ।
- `trim_matches(...)` दोनों सिरों से कैरेक्टर हटाता है। क्लोज़र `|c: char| !c.is_alphanumeric()` हर उस कैरेक्टर
  के लिए true है जो न अक्षर है न अंक, जैसे विराम-चिह्न ([अध्याय 11](11-closures-and-iterators.md))।
- `.to_lowercase()` एक नया `String` बनाता है, जिसका ओनर हम होते हैं। हमें उसका ओनर होना ही है, क्योंकि मैप उसे
  सहेजेगा।
- `if word.is_empty() { continue; }` ऐसे “शब्द” को छोड़ देता है जो सिर्फ़ विराम-चिह्न था, जैसे `...`।
- `*counts.entry(word).or_insert(0) += 1;` [अध्याय 8](08-collections.md) की गिनने वाली पंक्ति है। यहां
  `word` मैप में **मूव** हो जाता है। इस पंक्ति के बाद वह हमारा नहीं रहता ([अध्याय 4](04-ownership.md))।

ध्यान दें कि फ़ंक्शन `&str` लेता है, `String` नहीं। वह सिर्फ़ टेक्स्ट पढ़ता है, इसलिए उधार लेता है ([अध्याय
5](05-borrowing.md))। कॉलर एक लिटरल दे सकते हैं, `&` से उधार दिया गया `String` दे सकते हैं, या उसका कोई
हिस्सा।

## क़दम 2: सबसे ऊपर के कुछ शब्द चुनें

`HashMap` में कोई क्रम नहीं होता, इसलिए हम उसे जोड़ियों के `Vec` में बदलते हैं और उसे सॉर्ट करते हैं। हमें सबसे बड़ी गिनती
पहले चाहिए, और बराबर गिनती वालों में शब्द A से Z के क्रम में, ताकि आउटपुट हर बार एक जैसा रहे।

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

**आउटपुट**

``` text
   3  b
   2  a
```

नया फ़ंक्शन `top_n` है। आइए उसके हिस्से देखें।

- `counts: HashMap<...>` मैप को **मान के रूप में** लेता है। यह फ़ंक्शन मैप का आख़िरी इस्तेमाल करने वाला है, इसलिए वह
  ओनरशिप ले लेता है, और `into_iter()` जोड़ियों को बिना कॉपी किए बाहर मूव कर देता है।
- `.sort_by(|a, b| ...)` एक क्लोज़र से सॉर्ट करता है। `b.1.cmp(&a.1)` गिनतियों की तुलना `b` को पहले रखकर
  करता है, जिससे क्रम उलट जाता है और सबसे बड़ी गिनती पहले आती है। `.then(...)` तभी काम में आता है जब गिनतियां
  बराबर हों, और तब वह शब्दों की तुलना करता है, `a` को `b` से पहले रखकर।
- `truncate(n)` सूची को ज़्यादा से ज़्यादा `n` चीज़ों तक काट देता है। अगर चीज़ें कम हैं, तो वह कुछ नहीं करता।

जोड़ियां टपल `(String, usize)` हैं। `.0` शब्द है और `.1` गिनती ([अध्याय 2](02-values-and-variables.md))।

## क़दम 3: लॉजिक का टेस्ट करें

दोनों फ़ंक्शन शुद्ध हैं, इसलिए टेस्ट लिखना आसान है। हम सबसे नीचे एक टेस्ट मॉड्यूल जोड़ते हैं ([अध्याय
12](12-modules-crates-tests.md))। हर टेस्ट किसी फ़ंक्शन को छोटे इनपुट के साथ कॉल करता है और जवाब जांचता है।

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

**टर्मिनल**

``` bash
cargo test
```

**आउटपुट**

``` text
running 3 tests
test tests::counts_words_ignoring_case_and_punctuation ... ok
test tests::empty_text_has_no_words ... ok
test tests::top_n_sorts_by_count_then_name ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

सब हरा। बीच वाला टेस्ट सबसे दिलचस्प है: वह एक ऐसी स्थिति जांचता है जिसे भूलना आसान है, यानी सिर्फ़ विराम-चिह्नों से
बना इनपुट। बाद में जब आपको कोई बग मिले, तो पहले इसी तरह का एक टेस्ट जोड़ें।

## क़दम 4: फ़ाइलें, आर्ग्युमेंट और त्रुटियां

अब बाहरी दुनिया। हमें कमांड-लाइन आर्ग्युमेंट पढ़ने हैं, फ़ाइल या स्टैंडर्ड इनपुट से टेक्स्ट लेना है, और समस्याओं की सूचना शिष्टता
से देनी है। इनमें से हर काम नाकाम हो सकता है, इसलिए हम `main` से `Result` लौटाते हैं और `?` इस्तेमाल करते हैं
([अध्याय 9](09-errors.md))।

`main` को इससे बदल दें:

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

इसे धीरे-धीरे पढ़ें। इसमें बहुत-सी वे चीज़ें हैं जो आप जानते हैं।

- `env::args()` कमांड-लाइन के शब्दों पर एक इटरेटर देता है। पहला शब्द प्रोग्राम का अपना नाम होता है, इसलिए
  `.skip(1)` उसे हटा देता है। `args.next()` अगला शब्द `Option<String>` के रूप में लेता है: उपयोगकर्ता ने टाइप
  किया हो तो `Some`, न किया हो तो `None`।
- `match args.next() { Some(text) => text.parse()?, None => 5 }` वैकल्पिक गिनती पढ़ता है। अगर उपयोगकर्ता
  ने कुछ ऐसा टाइप किया जो संख्या नहीं है, तो `?` त्रुटि को `main` से लौटा देता है। कुछ टाइप नहीं किया, तो डिफ़ॉल्ट
  5 है।
- `match path { ... }` तय करता है कि टेक्स्ट कहां से आए। `fs::read_to_string(path)?` पूरी फ़ाइल को एक
  `String` में पढ़ता है, और `?` ग़ायब फ़ाइल को संभालता है। फ़ाइल न हो, तो `io::read_to_string(io::stdin())?`
  वह सब कुछ पढ़ता है जो पाइप से आता है।
- `for` लूप हर जोड़ी को छापता है। `{count:>4}` गिनती को चार कॉलम में दाईं ओर जमाता है।
- `Ok(())` कहता है: सब ठीक रहा, और लौटाने को कुछ नहीं है।

ऊपर `use` की पंक्तियां जोड़ें, और यह रहा पूरा प्रोग्राम:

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

`///` वाले कमेंट *डॉक कमेंट (doc comments)* हैं: वे अपने नीचे की चीज़ का वर्णन करती हैं, और औज़ार उन्हें दस्तावेज़ में बदल
सकते हैं।

## क़दम 5: चलाकर देखें

प्रोजेक्ट फ़ोल्डर में `story.txt` नाम की एक छोटी टेक्स्ट फ़ाइल बनाएं:

``` text
The fox jumped over the fence. The dog, the cat and the fox were friends.
Was the fox quick? The fox was very quick, and the dog was not.
```

अब इसे चलाएं: गिनती के साथ, गिनती के बिना, और पाइप से:

**टर्मिनल**

``` bash
cargo run -- story.txt 3
```

**आउटपुट**

``` text
   8  the
   4  fox
   3  was
```

(`--` `cargo` को बताता है कि इसके बाद का हिस्सा *आपके* प्रोग्राम का है, `cargo` का नहीं।)

**टर्मिनल**

``` bash
cargo run -- story.txt
```

**आउटपुट**

``` text
   8  the
   4  fox
   3  was
   2  and
   2  dog
```

**टर्मिनल**

``` bash
echo "to be or not to be" | cargo run --
```

**आउटपुट**

``` text
   2  be
   2  to
   1  not
   1  or
```

बराबर गिनती वाले A से Z के क्रम में आते हैं, इसलिए `be` `to` से पहले है, और `not` `or` से पहले। यही व्यवहार हमने टेस्ट
किया था।

अब देखें कि त्रुटि कैसी दिखती है, ग़लत गिनती के लिए और ग़ायब फ़ाइल के लिए:

**टर्मिनल**

``` bash
cargo run -- story.txt abc
cargo run -- missing.txt
```

**आउटपुट**

``` text
Error: ParseIntError { kind: InvalidDigit }
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

दोनों साफ़-सुथरे ढंग से नाकाम होते हैं, एक संदेश और शून्य से अलग एक्ज़िट कोड के साथ, और कुछ भी पैनिक नहीं करता। संदेश बहुत
मित्रवत नहीं हैं, और यह आपके लिए ख़ुद करने लायक़ पहला सुधार है (नीचे *ख़ुद बनाएं* देखें)।

## आख़िरी निखार

दो औज़ार आपके कोड को सबके कोड जैसा बना देते हैं। प्रोजेक्ट साझा करने से पहले इन्हें चलाएं:

**टर्मिनल**

``` bash
cargo fmt
cargo clippy
```

`cargo fmt` आपके कोड को मानक तरीक़े से फ़ॉर्मैट करता है। `cargo clippy` एक लिंटर (linter) है: वह आपका कोड पढ़कर
सुधार सुझाता है, अक्सर समझाने के साथ। इस अध्याय का प्रोग्राम दोनों से बिना किसी संदेश के निकल जाता है।

जब आप दूसरों को देने के लिए एक तेज़ प्रोग्राम चाहें, तो उसे रिलीज़ मोड में बिल्ड करें:

**टर्मिनल**

``` bash
cargo build --release
```

नतीजा `target/release/wordfreq` में होता है। आप उस एक फ़ाइल को उसी तरह के दूसरे कंप्यूटर पर (वही ऑपरेटिंग सिस्टम
और CPU) कॉपी कर सकते हैं, वहां Rust इंस्टॉल हुए बिना।

## देखें कि आपने क्या-क्या इस्तेमाल किया

इस छोटे प्रोग्राम में किताब का बड़ा हिस्सा काम आया:

| विचार                           | कहां आया                               | अध्याय |
|---------------------------------|---------------------------------------|-------|
| फ़ंक्शन, `if`, `for`, `continue`   | `count_words`                         | 3     |
| `&str` से उधार लेना               | `text` पैरामीटर                        | 5     |
| ओनरशिप और मूव                    | `word` मैप में मूव हुआ, `counts` `top_n` में | 4     |
| टपल                             | `(String, usize)`                     | 2     |
| `HashMap`, `Vec`, `String`      | डेटा                                   | 8     |
| `Option` और `match`             | आर्ग्युमेंट                                | 7     |
| `Result`, `?`, `Box<dyn Error>` | `main`                                | 9     |
| क्लोज़र, सॉर्टिंग                   | `trim_matches`, `sort_by`             | 11    |
| `mod tests`, `assert_eq!`       | टेस्ट                                   | 12    |

## ख़ुद बनाएं

> **ख़ुद बनाएं.**
>
> एक या ज़्यादा चुनें, और उन्हें एक-एक करके करें, हर बार के बाद टेस्ट चलाते हुए।
>
> 1.  **एक मित्रवत त्रुटि।** अगर फ़ाइल खोली न जा सके, तो कच्ची त्रुटि की जगह `could not read 'missing.txt'`
>     छापें। (संकेत: `fs::read_to_string(&path)` पर `match` इस्तेमाल करें, और `eprintln!` से स्टैंडर्ड एरर में छापने
>     के बाद `std::process::exit(1)`।)
> 2.  **न्यूनतम लंबाई।** एक तीसरा आर्ग्युमेंट जोड़ें, शब्द की न्यूनतम लंबाई, और उससे छोटे शब्दों को अनदेखा करें। पहले एक
>     टेस्ट लिखें।
> 3.  **प्रतिशत दिखाएं।** हर शब्द के लिए यह भी छापें कि वह कुल शब्दों का कितने प्रतिशत है। इसके लिए आपको कुल संख्या
>     चाहिए।
> 4.  **सबसे लंबे शब्द।** एक फ़ंक्शन `longest_words(counts, n)` और उसका एक टेस्ट जोड़ें।
> 5.  **एक स्ट्रक्ट।** टपल की जगह `struct WordCount { word: String, count: usize }` रखें,
>     `#[derive(Debug, PartialEq)]` के साथ। टेस्ट अपडेट करें।

## ख़ुद को परखें

> **ख़ुद को परखें.**
>
> 1.  `main` की तुलना में `count_words` टेस्ट करने के लिए अच्छा फ़ंक्शन क्यों है?
> 2.  `count_words` `String` की जगह `&str` क्यों लेता है?
> 3.  `sort_by` के क्लोज़र में `.then(...)` क्या करता है?
> 4.  `main` के अंत में `Ok(())` का क्या मतलब है?
> 5.  अगर उपयोगकर्ता ऐसी फ़ाइल दे जो मौजूद नहीं है, तो क्या होगा? यह कौन-सी पंक्ति तय करती है?
> 6.  *[अध्याय 5](05-borrowing.md) से:* किसी फ़ंक्शन का किसी मान को उधार लेने का क्या मतलब है?
> 7.  *[अध्याय 4](04-ownership.md) से:* `*counts.entry(word).or_insert(0) += 1;` के बाद, क्या आप अब भी
>     `word` इस्तेमाल कर सकते हैं? क्यों या क्यों नहीं?
>
> [उत्तर किताब के अंत में हैं।](answers.md#answers-13-project-wordfreq)

> **सारांश.**
>
> - प्रोग्राम को शुद्ध लॉजिक (जिसे परखना आसान है) और इनपुट/आउटपुट (जिसे पतला रखा जाए) में बांटें।
> - छोटे क़दमों में योजना बनाएं, और हर क़दम के बाद कोड चलाएं।
> - `main` `Result<(), Box<dyn Error>>` लौटा सकता है, ताकि फ़ाइलों और संख्याओं के लिए `?` काम करे।
> - टेस्ट लॉजिक की रक्षा करते हैं। `cargo fmt` और `cargo clippy` कोड को सुघड़ रखते हैं।
> - अब आप Rust का मूल जानते हैं। परिशिष्टों में आपको एक फ़ील्ड गाइड, एक चीट शीट, एक शब्दावली और आगे के क़दम मिलेंगे।
