<!-- i18n: source=a09ed981 status=draft -->

# Collections : Vec, String et HashMap

<div class="lede">

Les tableaux ont une taille fixe. Les vrais programmes ont besoin de listes qui grandissent, de
texte qui change et de recherches par nom. La bibliothèque standard vous donne pour cela trois
collections, qui couvrent l’essentiel de ce dont les débutants ont besoin.

</div>

> **Ce que vous allez apprendre.**
>
> - Comment utiliser `Vec<T>`, une liste qui grandit.
> - Comment `String` fonctionne vraiment, et pourquoi vous ne pouvez pas l’indexer avec un nombre.
> - Comment utiliser `HashMap<K, V>` pour retrouver des valeurs grâce à une clé.
> - Comment la possession et l’emprunt s’appliquent aux valeurs contenues dans des collections.

## Vec : une liste qui grandit

Un `Vec<T>` (on dit « vecteur ») contient un nombre quelconque de valeurs d’un seul type `T`, les
unes après les autres. Les valeurs vivent sur le tas (heap), si bien que la liste peut grandir
pendant que le programme s’exécute.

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

**Sortie**

``` text
[90, 75, 82]
first = 90, count = 3
[60, 99]
```

`Vec::new()` crée une liste vide, et `push` ajoute à la fin. La macro `vec![...]` crée une liste
avec des valeurs de départ. Vous lisez un élément avec `scores[0]`, en comptant à partir de zéro.

### Quand l’indice est faux

> **Prédisez d'abord.**
>
> Que se passe-t-il si vous demandez un élément qui n’existe pas, comme `v[99]` dans une liste de
> trois ?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    println!("{}", v[99]);
}
```

**Ce que dit le programme**

``` text
index out of bounds: the len is 3 but the index is 99
```

Le programme s’arrête avec une *panique* (*panic*). C’est une façon sûre d’échouer : il termine le
programme avec un message, au lieu de lire une mémoire qui n’est pas la vôtre, comme cela pourrait
arriver en C. Si l’absence d’un élément est normale et n’est pas un bogue, utilisez `get`, qui
renvoie une valeur `Option` :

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

**Sortie**

``` text
no item at 99
Some(2)
```

### Parcourir un Vec

Utilisez `for`. Empruntez la liste avec `&` pour lire, ou avec `&mut` pour modifier chaque élément.
Si vous écrivez `for x in v` sans emprunt, la boucle **prend** la liste, parce que `for` déplace ce
qu’il parcourt.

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

**Sortie**

``` text
read 1
read 2
read 3
[10, 20, 30]
```

Dans la deuxième boucle, `x` est un `&mut i32` : une référence vers l’élément. Le `*` de `*x *= 10`
signifie « la chose vers laquelle `x` pointe ». Vous en avez besoin pour modifier le nombre
lui-même.

Vous retrouvez ici la règle du [chapitre 5](05-borrowing.md). Vous ne pouvez pas faire un `push` sur
`v` pendant qu’une boucle le lit. La boucle détient une référence `&`, et le rédacteur doit donc
attendre.

### Comment un Vec grandit

Un `Vec` garde de la place en réserve, si bien que la plupart des `push` n’ont pas besoin de
nouvelle mémoire. Sa *longueur* (*length*) est le nombre d’éléments qu’il contient. Sa *capacité*
(*capacity*) est le nombre d’éléments pour lesquels il a de la place. Quand il est plein, il demande
un bloc plus grand, en général deux fois plus grand, et y déplace les éléments. Nous l’avons mesuré
(Figure 13). Vous n’avez pas besoin de gérer cela. Mais il est utile de le savoir, car cela explique
pourquoi le `push` du [chapitre 5](05-borrowing.md) peut invalider une référence.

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

**Sortie**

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
alt="Figure 13. Capacité d’un Vec&lt;i32&gt; à mesure que l’on y ajoute 100 valeurs. Les nombres exacts sont un détail d’implémentation et peuvent changer dans d’autres versions de Rust." />
<figcaption aria-hidden="true"><strong>Figure 13.</strong> Capacité d’un <code>Vec&lt;i32&gt;</code>
à mesure que l’on y ajoute 100 valeurs. Les nombres exacts sont un détail d’implémentation et
peuvent changer dans d’autres versions de Rust.</figcaption>
</figure>

## String : du texte qui grandit

Une `String` est un `Vec` d’octets dont on sait qu’ils forment un texte valide. C’est pourquoi les
deux se comportent de façon semblable. Vous en créez une, vous y ajoutez du texte, et vous joignez
des chaînes :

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

**Sortie**

``` text
hello world
tic-tac
Ada wrote 3 programs
```

Regardez `a + "-" + &b`. Le `+` prend `a` par valeur : `a` est donc déplacée et ne peut plus être
utilisée. Le côté droit est du texte emprunté. La macro `format!` est la méthode facile : elle
fonctionne comme `println!` et renvoie une nouvelle `String`, sans rien déplacer.

### Pourquoi vous ne pouvez pas indexer une String

Vous avez sans doute déjà essayé `s[0]` dans un autre langage. Rust refuse.

**src/main.rs**

``` rust
fn main() {
    let s = String::from("hello");
    let c = s[0];
    println!("{c}");
}
```

**Ce que dit le compilateur**

``` text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:15
  |
3 |     let c = s[0];
  |               ^ string indices are ranges of `usize`
```

La raison, c’est Unicode. Le texte est stocké en UTF-8, où un caractère peut occuper de un à quatre
octets. L’octet 0 peut être la moitié d’un caractère. Comptez les octets et les caractères de
`"héllo"` :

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

**Sortie**

``` text
bytes = 6, chars = 5
a
ñ
b
```

`len()` compte les **octets**. `é` en prend deux. Utilisez `.chars()` pour parcourir les caractères
(une lettre accentuée écrite en deux parties compte pour deux), et découpez avec un intervalle
(`&s[0..2]`) seulement si vous êtes sûr des positions des octets. Une tranche qui coupe un caractère
en deux panique. Cette rigueur évite toute une famille de bogues de texte.

## HashMap : retrouver des valeurs par leur clé

Une `HashMap<K, V>` stocke des paires : une clé de type `K` et une valeur de type `V`. Vous demandez
une valeur grâce à sa clé, et elle est trouvée rapidement. C’est ce que d’autres langages appellent
un dictionnaire, une map ou un objet. En français, on parle de *table de hachage* (*hash map*).

Elle n’est pas dans le prélude (prelude), il faut donc l’importer avec `use` :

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

**Sortie**

``` text
Some(36)
None
2
Some(37)
```

`get` renvoie une valeur `Option`, car la clé peut ne pas exister. Insérer une clé qui existe déjà
remplace sa valeur. Comme les clés sont ici des `String` possédées, `insert` les prend : la table
devient leur propriétaire.

### Compter avec entry

Une tâche très courante est « ajouter un au compteur de cette clé, en partant de zéro si elle est
nouvelle ». La méthode `entry` le fait en une ligne :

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

**Sortie**

``` text
and: 2
bat: 1
cat: 1
hat: 1
the: 3
```

Lisez la ligne clé morceau par morceau. `counts.entry(word)` cherche la clé. `.or_insert(0)` y met
un `0` si elle est nouvelle, et dans tous les cas renvoie une référence mutable vers la valeur. Le
`*` et le `+= 1` ajoutent alors un.

> **Attention.**
>
> Une `HashMap` n’a **pas d’ordre fixe**. Si vous l’affichez en la parcourant avec une boucle,
> l’ordre peut changer d’une exécution à l’autre. Dès que l’ordre compte, collectez les éléments
> dans un `Vec` et triez-le d’abord, comme le fait l’exemple.

> **Vous venez d'un autre langage ?.**
>
> - **Python :** `Vec` est une `list`, `HashMap` est un `dict`. Le `dict` de Python se souvient de
>   l’ordre d’insertion, ce que ne fait pas une `HashMap` de Rust. Le `Vec` trié ressemble à
>   `sorted(d.items())`.
> - **JavaScript :** `Vec` est un `Array`, `HashMap` est une `Map`. Les listes de Rust ne
>   contiennent qu’un seul type.
> - **Java et C# :** `Vec<T>` correspond à `ArrayList<T>`/`List<T>`, et `HashMap<K, V>` à
>   `HashMap`/`Dictionary`.

## Remettez les lignes dans l’ordre

> **Remettez les lignes dans l'ordre.**
>
> Ce programme garde les scores supérieurs à 50 d’une liste et affiche combien il y en a. Remettez
> les lignes dans l’ordre.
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

## Essayez

> **Essayez.**
>
> 1.  Ajoutez une ligne qui retire le dernier élément de `scores` : `let last = scores.pop();`. Quel
>     est le type de `last` ?
> 2.  Dans l’exemple du comptage, comptez les **lettres** d’un mot au lieu de ses mots. Utilisez
>     `.chars()`.
> 3.  Essayez `let c = s.chars().nth(0);` sur une `String`. Que renvoie-t-il ?
> 4.  Mettez `v.push(4)` à l’intérieur de la boucle `for x in &v` et lisez l’erreur.

## Créez-le

> **Créez-le.**
>
> Écrivez un programme qui stocke une table associant des noms à des numéros de téléphone, ajoute
> trois entrées, puis cherche deux noms, l’un présent et l’autre absent. Affichez `not found` pour
> l’absent avec `match`.
>
> Pour aller plus loin : écrivez `fn longest(words: &[String]) -> Option<&String>` qui renvoie le
> mot le plus long, ou `None` pour une liste vide.

## Testez-vous

> **Testez-vous.**
>
> 1.  Que renvoie `Vec::get(i)`, et en quoi diffère-t-il de `v[i]` ?
> 2.  Pourquoi `for x in v` vous empêche-t-il d’utiliser `v` après la boucle, et qu’écrivez-vous
>     pour garder `v` ?
> 3.  Pourquoi Rust n’autorise-t-il pas `my_string[0]` ?
> 4.  Que fait `*counts.entry(word).or_insert(0) += 1;` ?
> 5.  Pourquoi devriez-vous trier avant d’afficher une `HashMap` ?
> 6.  *[Chapitre 7](07-enums-and-match.md) :* Quelles sont les deux variantes de `Option<T>` ?
> 7.  *[Chapitre 5](05-borrowing.md) :* Pourquoi ne pouvez-vous pas faire un `push` sur un `Vec`
>     pendant que vous détenez une référence vers l’un de ses éléments ?
>
> [Les réponses se trouvent à la fin du livre.](answers.md#answers-08-collections)

> **En résumé.**
>
> - `Vec<T>` est une liste qui grandit. Utilisez `get` quand l’absence d’un élément est normale.
> - `String` est du texte qui grandit, stocké en UTF-8. Vous ne pouvez pas l’indexer par un nombre,
>   mais vous pouvez parcourir ses `chars()`.
> - `HashMap<K, V>` retrouve des valeurs grâce à une clé. `entry(...).or_insert(...)` est la façon
>   de compter ou de regrouper.
> - Les collections possèdent leurs éléments. Empruntez-les (`&`, `&mut`) pour les lire ou les
>   modifier sans les prendre.
