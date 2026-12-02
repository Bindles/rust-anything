<!-- i18n: source=ea6859c1 status=draft -->

# Gérer les erreurs

<div class="lede">

Les choses tournent mal : un fichier manque, un utilisateur saisit « forty » là où l’on attend un
nombre, un appel réseau échoue. Rust fait de ces cas une partie du type d’une fonction, de sorte que
vous ne pouvez pas les oublier. Ce chapitre vous montre comment.

</div>

> **Ce que vous allez apprendre.**
>
> - La différence entre un bogue (une panique) et un échec attendu (un `Result`).
> - Comment fonctionne `Result<T, E>`, et comment le traiter avec `match`.
> - Comment l’opérateur `?` remonte une erreur jusqu’à l’appelant.
> - Dans quels cas `unwrap` et `expect` sont acceptables.

## Deux sortes d’échecs

Rust répartit les échecs en deux groupes.

- **Les bogues.** Le programme se trouve dans un état qui devrait être impossible : un indice
  au-delà de la fin, une valeur qui devait être là. La bonne réaction est de s’arrêter, bruyamment.
  Rust appelle cela une **panique** (panic).
- **Les échecs attendus.** Un fichier peut ne pas exister. Une saisie peut ne pas être un nombre.
  Tout cela est normal, et c’est au programme de décider quoi faire. Rust les renvoie sous la forme
  d’un **`Result`**.

Vous avez déjà rencontré des paniques : `v[99]` sur une liste trop courte. Vous pouvez aussi en
provoquer une à la main avec `panic!("message")`, ou en appelant la méthode `unwrap` sur quelque
chose qui a échoué :

> **Prédisez d'abord.**
>
> `"forty"` n’est pas un nombre. D’après vous, que fait `parse`, et que fait `unwrap` du résultat ?

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "forty".parse().unwrap();
    println!("{n}");
}
```

**Ce que dit le programme**

``` text
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

Une panique affiche l’endroit et la raison, et le programme se termine avec un code de sortie (exit
code) différent de zéro. C’est acceptable quand il s’agit d’un bogue. Ce ne l’est pas pour quelque
chose qu’un utilisateur peut provoquer en tapant au clavier, et c’est pourquoi la section suivante
compte.

## Result : la réussite ou l’échec, sous forme de valeur

La méthode `parse` ne devine pas. Elle renvoie un `Result`, une énumération (enum) de la
bibliothèque standard :

``` text
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Ok(value)` contient la valeur obtenue en cas de réussite, de type `T`. `Err(error)` contient
l’erreur, de type `E`. C’est la même idée que le type `Option` du
[chapitre 7](07-enums-and-match.md), avec une raison attachée à l’échec. Utilisez `match` pour
traiter les deux cas :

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

**Sortie**

``` text
    42 -> number 42
 forty -> not a number (invalid digit found in string)
    -7 -> number -7
```

`parse::<i32>()` indique à `parse` quel type produire. Le petit `::<i32>` s’appelle un *turbofish*
(« poisson turbo »). Vous l’écrivez quand Rust ne peut pas deviner le type tout seul.

## Renvoyer un Result depuis vos propres fonctions

Quand votre propre fonction peut échouer, faites-lui renvoyer un `Result`. Ici, l’erreur est une
simple chaîne `String`, ce qui suffit pour un premier programme :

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

**Sortie**

``` text
age 36
age 12
problem: 'abc' is not a number
problem: 200 is too old to be true
```

La signature `Result<u32, String>` est une promesse faite à chaque appelant : *vous obtiendrez un
âge, ou vous obtiendrez un message qui explique pourquoi vous n’en avez pas.* Un appelant ne peut
pas utiliser l’âge sans avoir d’abord traité le cas `Err`.

## L’opérateur ?

Quand une fonction appelle plusieurs choses qui peuvent échouer, traiter chacune avec `match`
devient bruyant. L’opérateur `?` fait à votre place ce qu’on veut presque toujours : si la valeur
est `Ok`, il en sort la valeur et continue. Si c’est `Err`, il **renvoie aussitôt cette erreur
depuis la fonction courante** (Figure 14).

<figure>
<img src="figures/result.svg"
alt="Figure 14. Trois étapes, dont chacune peut échouer. À chaque ?, le programme reste sur la voie Ok ou part sur la voie Err et saute le reste." />
<figcaption aria-hidden="true"><strong>Figure 14.</strong> Trois étapes, dont chacune peut échouer.
À chaque ?, le programme reste sur la voie Ok ou part sur la voie Err et saute le
reste.</figcaption>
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

**Sortie**

``` text
Ok(6)
Err(ParseIntError { kind: InvalidDigit })
```

La ligne `part.trim().parse()?` est le cœur du sujet. Sur un mauvais nombre, `sum_numbers` s’arrête
à cet instant et donne l’erreur à son appelant. Il n’y a pas de `match`, et l’erreur ne peut pas
être ignorée. Le `?` abrège « ou renvoie l’erreur ». Il convertit aussi l’erreur dans le type
d’erreur de la fonction, et c’est pourquoi `Box<dyn Error>` peut accueillir n’importe quelle erreur
standard.

Vous ne pouvez utiliser `?` que dans une fonction qui renvoie elle-même un `Result` (ou une valeur
`Option`). Par défaut, `main` ne renvoie rien, donc ceci échoue :

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "42".parse()?;
    println!("{n}");
}
```

**Ce que dit le compilateur**

``` text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:30
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = "42".parse()?;
  |                              ^ cannot use the `?` operator in a function that returns `()`
```

Le message complet du compilateur propose aussi la correction : faire renvoyer un `Result` à `main`.
Le type habituel pour les débutants est `Result<(), Box<dyn Error>>`. Lisez-le ainsi : « rien en cas
de réussite, ou *n’importe quelle erreur* en cas d’échec ». Le `Box<dyn Error>` est une boîte qui
peut contenir n’importe quel type d’erreur, donc `?` fonctionne avec tous.

**src/main.rs**

``` rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "forty".parse()?;
    println!("{n}");
    Ok(())
}
```

**Ce que dit le programme**

``` text
Error: ParseIntError { kind: InvalidDigit }
```

Quand `main` renvoie une valeur `Err`, le programme l’affiche et se termine avec un code d’échec.
Quand tout se passe bien, `main` finit par `Ok(())` : le `()` signifie « rien à renvoyer », et `Ok`
l’enveloppe. Ce schéma est la base du projet du [chapitre 13](13-project-wordfreq.md).

## Transformer une valeur Option en valeur Result

Parfois, vous avez une valeur `Option` et vous voulez une erreur accompagnée d’une raison. La
méthode `ok_or` s’en charge :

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

**Sortie**

``` text
Ok("hello")
Err("the text is empty")
```

## Lire une saisie

Un vrai programme obtient son texte de l’utilisateur. Celui-ci lit une ligne et essaie de la
transformer en nombre. Vous ne pouvez pas l’exécuter dans le cadre de ce livre, parce qu’il attend
que vous tapiez quelque chose, mais vous pouvez le lancer vous-même avec `cargo run` :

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

La méthode `read_line` renvoie elle aussi un `Result`, parce que la lecture peut échouer. Ici, nous
utilisons `expect`, qui fait paniquer le programme avec notre message. Pour un tout petit programme,
c’est acceptable. Un outil sur lequel des gens comptent utiliserait `?`. La ligne
`read_line(&mut input)` passe notre `String` en emprunt mutable (`&mut`), et `read_line` y ajoute le
texte tapé (encore le [chapitre 5](05-borrowing.md)).

## Quand unwrap est-il acceptable ?

`unwrap()` et `expect("why this cannot fail")` transforment une erreur en panique. Utilisez-les :

- **dans les exemples et les expériences rapides**, où un plantage ne gêne personne,
- **dans les tests**, où une panique est la façon dont un test échoue,
- **quand vous savez que l’échec est impossible**, par exemple en analysant un littéral que vous
  venez d’écrire : `"42".parse::<i32>().unwrap()`.

Si vous utilisez `expect`, écrivez la *raison* pour laquelle l’appel devrait fonctionner. Quand il
échoue, vous apprenez ce que l’auteur croyait :

``` text
la liste ne devrait pas être vide
```

Ne les utilisez pas pour tout ce qu’un utilisateur, un fichier ou le réseau peut faire mal tourner.
Dans ces cas-là, renvoyez un `Result` et utilisez `?`.

> **Vous venez d'un autre langage ?.**
>
> - **JavaScript, Python, Java, C# :** les exceptions remontent la pile d’appels (call stack), et en
>   Python, en JavaScript et en C# la signature de la fonction ne vous prévient pas. (Les exceptions
>   vérifiées de Java le font, mais seulement certaines.) En Rust, la possibilité d’un échec figure
>   dans le type de retour, et `?` est une façon visible, en un seul caractère, de la remonter.
> - **Go :** `Result` et `?` expriment la même idée que
>   `val, err := ...; if err != nil { return err }`, avec la vérification intégrée au type.
> - **C :** fini les codes de retour `-1` que personne ne vérifie. Un `Result` ignoré provoque un
>   avertissement du compilateur.

## Remettez les lignes dans l’ordre

> **Remettez les lignes dans l'ordre.**
>
> Cette fonction lit un nombre dans un texte et le double, ou renvoie l’erreur d’analyse. Remettez
> les lignes dans l’ordre.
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

## Essayez

> **Essayez.**
>
> 1.  Dans `parse_age`, ajoutez une deuxième règle : un âge inférieur à 1 est lui aussi une erreur.
> 2.  Dans `sum_numbers`, ajoutez un nombre trop grand pour un `i32`, comme `99999999999`, et lisez
>     l’erreur. Est-elle du même genre que `InvalidDigit` ?
> 3.  Remplacez `?` par `.unwrap()` dans `sum_numbers` et appelez la fonction avec `"1, x"`.
>     Qu’est-ce qui change ?
> 4.  Faites renvoyer `Result<(), Box<dyn Error>>` à `main` et utilisez `?` sur l’un des appels.

## Créez-le

> **Créez-le.**
>
> Écrivez `fn divide(a: f64, b: f64) -> Result<f64, String>`, qui renvoie une erreur quand `b` vaut
> zéro. Appelez-la avec quelques paires de nombres et affichez chaque réponse ou chaque message.
>
> Écrivez ensuite `fn average(numbers: &[f64]) -> Result<f64, String>`, qui renvoie une erreur pour
> une tranche vide et, sinon, la moyenne. Indice : `numbers.iter().sum::<f64>()`.

## Testez-vous

> **Testez-vous.**
>
> 1.  Quelle est la différence entre une panique et un `Result` ? Donnez un exemple de chacun.
> 2.  Quelles sont les deux variantes de `Result<T, E>` ?
> 3.  Que fait `?` sur un `Err` ? Sur un `Ok` ?
> 4.  Pourquoi `?` ne compile-t-il pas dans un `main` qui ne renvoie rien ?
> 5.  Citez un endroit où `unwrap` convient et un endroit où il ne convient pas.
> 6.  *[Chapitre 7](07-enums-and-match.md) :* Quelle est la différence entre `Option` et `Result` ?
> 7.  *[Chapitre 8](08-collections.md) :* Que renvoie `v.get(99)` pour une liste trop courte ?
>
> [Les réponses se trouvent à la fin du livre.](answers.md#answers-09-errors)

> **En résumé.**
>
> - Une panique sert aux bogues. Un `Result<T, E>` sert aux échecs que vous attendez.
> - `match` traite `Ok` et `Err`. `?` remonte un `Err` jusqu’à l’appelant et extrait la valeur d’un
>   `Ok`.
> - Une fonction qui utilise `?` doit elle-même renvoyer un `Result`. Pour `main`, utilisez
>   `Result<(), Box<dyn Error>>`.
> - `unwrap` et `expect` paniquent. Réservez-les aux tests, aux expériences et aux cas impossibles.
