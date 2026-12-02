<!-- i18n: source=45a1d5c2 status=draft -->

# Valeurs et variables

<div class="lede">

Un programme, c’est surtout des valeurs qui circulent : des nombres, du texte, des réponses par oui
ou par non. Ce chapitre montre comment Rust les stocke, pourquoi les variables ne peuvent pas
changer sauf si vous le demandez, et quels sont les types de base.

</div>

> **Ce que vous allez apprendre.**
>
> - Comment `let` crée une variable, et pourquoi elle est fixe par défaut.
> - À quoi servent `mut`, le masquage et `const`.
> - Les types de base : entiers, flottants, `bool`, `char`, tuples et tableaux.
> - Comment afficher des valeurs avec `{}` et `{:?}`.

## Les variables sont fixes par défaut

Vous créez une variable avec `let`. Une fois qu’elle a une valeur, elle la garde.

> **Prédisez d'abord.**
>
> Ce programme compilera-t-il ? Sinon, de quoi le compilateur va-t-il se plaindre, à votre avis ?

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

Il ne compile pas. Voici ce que dit le compilateur, abrégé aux lignes importantes :

**Ce que dit le compilateur**

``` text
error[E0384]: cannot assign twice to immutable variable `x`
 --> src/main.rs:4:5
2 |     let x = 5;
  |         - first assignment to `x`
4 |     x = 6;
  |     ^^^^^ cannot assign twice to immutable variable
help: consider making this binding mutable
2 |     let mut x = 5;
  |         +++
```

*Immuable* veut dire « qui ne peut pas changer ». En Rust, une variable est immuable sauf si vous
ajoutez le mot-clé `mut`. Le compilateur vous montre même la correction : `let mut x = 5;`.

**src/main.rs**

``` rust
fn main() {
    let mut x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

**Sortie**

``` text
x is 5
x is 6
```

Pourquoi un langage vous ferait-il demander le droit de changer ? Parce que la plupart des variables
n’ont jamais besoin de changer, et quand vous lisez du code, une variable fixe est une chose de
moins à suivre. Un `mut` dans le code vous dit : *surveillez celle-ci.*

## Afficher des valeurs

Vous avez déjà vu `{x}` dans `println!`. Un nom de variable entre accolades est remplacé par la
valeur de cette variable. Vous pouvez aussi laisser les accolades vides et lister les valeurs après
le texte.

**src/main.rs**

``` rust
fn main() {
    let name = "Ada";
    let age = 36;
    println!("{name} is {age}");
    println!("{} is {}", name, age);
    println!("{:.2}", 3.14159);
    println!("{:>6}|{:<6}|{:^6}|", "ab", "cd", "ef");
}
```

**Sortie**

``` text
Ada is 36
Ada is 36
3.14
    ab|cd    |  ef  |
```

`{:.2}` veut dire « deux chiffres après la virgule ». `{:>6}` aligne à droite dans un champ de six
caractères de large, `{:<6}` aligne à gauche, et `{:^6}` centre. Vous n’avez pas besoin de les
mémoriser. Cherchez-les quand vous en avez besoin.

Pour les valeurs qui n’ont pas de forme texte simple, comme les tuples et les listes, utilisez
`{:?}`. Le `?` signifie « format de débogage » (debug) : une forme destinée aux programmeurs.

**src/main.rs**

``` rust
fn main() {
    let point = (3, 4);
    let primes = [2, 3, 5, 7];
    println!("{:?} and {:?}", point, primes);
}
```

**Sortie**

``` text
(3, 4) and [2, 3, 5, 7]
```

## Le masquage : une nouvelle variable avec le même nom

Vous pouvez créer une nouvelle variable avec `let` en utilisant un nom qui existe déjà. La nouvelle
variable *masque* (shadows) l’ancienne : à partir de cette ligne, le nom désigne la nouvelle
variable.

**src/main.rs**

``` rust
fn main() {
    let spaces = "   ";
    let spaces = spaces.len();
    println!("{spaces}");
}
```

**Sortie**

``` text
3
```

Le premier `spaces` est du texte. Le second `spaces` est un nombre. Le masquage vous permet de
changer de type tout en gardant un bon nom. `mut` ne le peut pas, parce qu’une variable `mut` garde
son type toute sa vie.

> **Attention.**
>
> `let x = 6;` n’est pas la même chose que `x = 6;`. La première forme crée une **nouvelle**
> variable. La seconde **modifie** une ancienne, et ne fonctionne qu’avec `mut`.

## Les constantes

Une `const` est une valeur fixée pour tout le programme. Par convention, son nom est en majuscules,
et elle doit avoir un type.

**src/main.rs**

``` rust
const SECONDS_PER_HOUR: u32 = 60 * 60;

fn main() {
    println!("{SECONDS_PER_HOUR}");
}
```

**Sortie**

``` text
3600
```

Utilisez une constante pour un nombre qui a un sens, afin que personne n’ait à se demander d’où
vient `3600`.

## Les types

Chaque valeur a un *type* : il dit de quelle sorte de chose il s’agit. Rust trouve généralement le
type pour vous (*inférence de types*, type inference), et vous pouvez aussi l’écrire avec
deux-points : `let x: i32 = 5;`.

**Les entiers** sont des nombres sans partie décimale. Le nom donne la taille : `i8`, `i16`, `i32`,
`i64`, `i128` sont signés (ils peuvent être négatifs). `u8`, `u16`, `u32`, `u64`, `u128` sont non
signés (zéro et au-delà). Si rien d’autre ne décide du type, un entier est un `i32`.

**Les nombres à virgule flottante** (les flottants) sont des nombres avec une partie décimale :
`f32` et `f64`. Par défaut, c’est `f64`.

**`bool`** vaut `true` ou `false`.

**`char`** est un seul caractère, entre apostrophes : `'a'`, `'7'`, `'é'`, `'🦀'`. Un `char` fait
quatre octets, il peut donc contenir n’importe quel caractère Unicode.

Les tailles sont réelles, et nous les avons mesurées (Figure 5). Un `char` fait quatre octets et un
`bool` un seul. Remarquez `String` et `&str` : ils prennent plus de place que la plupart des nombres
seuls, parce qu’ils retiennent aussi où se trouvent leurs caractères et combien il y en a ; `String`
retient en plus sa capacité (capacity). Nous y reviendrons au [chapitre 4](04-ownership.md).

<figure>
<img src="figures/type-sizes.svg"
alt="Figure 5. Taille en octets des types courants, mesurée avec std::mem::size_of. Les types texte, en orange, sont plus gros que la plupart des nombres parce qu’ils portent un pointeur et une longueur." />
<figcaption aria-hidden="true"><strong>Figure 5.</strong> Taille en octets des types courants,
mesurée avec std::mem::size_of. Les types texte, en orange, sont plus gros que la plupart des
nombres parce qu’ils portent un pointeur et une longueur.</figcaption>
</figure>

### Les types ne se mélangent pas

Rust ne convertit jamais discrètement un type de nombre en un autre. Additionner un `i32` et un
`i64` est une erreur.

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a + b);
}
```

**Ce que dit le compilateur**

``` text
error[E0308]: mismatched types
 --> src/main.rs:4:24
  |
4 |     println!("{}", a + b);
  |                        ^ expected `i32`, found `i64`
```

(Le compilateur affiche un second message semblable à propos de `i32 + i64`. Lisez le premier.) Pour
convertir, vous le dites avec `as` :

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a as i64 + b);

    let big = 300_i32;
    println!("{}", big as u8);

    let pi = 3.99_f64;
    println!("{}", pi as i32);
}
```

**Sortie**

``` text
15
44
3
```

Regardez les deux dernières lignes. `as` peut faire perdre de l’information. `300` ne tient pas dans
un `u8`, donc le résultat « fait le tour » et devient `44`. `3.99` devient `3` : les décimales sont
coupées. Convertissez exprès, et sachez ce que vous abandonnez.

> **Vous venez d'un autre langage ?.**
>
> - **JavaScript :** il n’y a là-bas qu’un seul type `number`. Rust en a plusieurs, et c’est vous
>   qui choisissez. Le `x | 0` de JavaScript fait tenir un nombre sur 32 bits, mais la valeur reste
>   un `number` ordinaire, et vous devez répéter l’astuce après chaque calcul. Un `i32` de Rust fait
>   toujours 32 bits.
> - **Python :** les entiers n’y débordent jamais. En Rust, un `i32` a une plage fixe. Dans une
>   compilation en mode debug (debug build), la dépasser arrête le programme par une panique. Dans
>   une compilation `--release`, la valeur fait le tour en silence, donc vérifiez la plage vous-même
>   quand cela compte.
> - **C et C++ :** Rust n’a aucune conversion automatique entre types de nombres. Il ne vous laisse
>   pas non plus lire une variable avant qu’elle ait une valeur.

## Tuples et tableaux

Un **tuple** regroupe quelques valeurs qui peuvent avoir des types différents. Sa taille est fixe.
Vous accédez à une partie avec un point et une position, en comptant à partir de zéro.

**src/main.rs**

``` rust
fn main() {
    let person = ("Ada", 36, true);
    println!("{} is {}", person.0, person.1);

    let (name, age, _) = person;
    println!("{name} / {age}");
}
```

**Sortie**

``` text
Ada is 36
Ada / 36
```

La ligne `let (name, age, _) = person;` *déballe* le tuple en trois parties. Le `_` veut dire « je
n’ai pas besoin de celle-ci ».

Un **tableau** (array) contient plusieurs valeurs du **même** type, lui aussi de taille fixe. Vous
accédez à un élément avec des crochets, là encore à partir de zéro.

**src/main.rs**

``` rust
fn main() {
    let days = ["Mon", "Tue", "Wed"];
    println!("{}", days[0]);
    println!("{}", days.len());

    let zeros = [0; 5];
    println!("{:?}", zeros);
}
```

**Sortie**

``` text
Mon
3
[0, 0, 0, 0, 0]
```

`[0; 5]` veut dire « cinq copies de 0 ». Les tableaux ne peuvent pas grandir. Quand il vous faudra
une liste qui grandit, vous utiliserez un `Vec`, au [chapitre 8](08-collections.md).

## Remettez les lignes dans l’ordre

> **Remettez les lignes dans l'ordre.**
>
> Ces lignes forment un programme qui affiche `area = 12`. Remettez-les dans le bon ordre.
>
> ``` text
> println!("area = {area}");
> let width = 3;
> fn main() {
> let area = width * height;
> let height = 4;
> }
> ```

## Essayez

> **Essayez.**
>
> 1.  Rendez `x` du premier exemple `mut`, puis changez `x` trois fois.
> 2.  Masquez `x` pour que le premier soit un nombre et le second le texte `"five"`. Affichez les
>     deux.
> 3.  Essayez `let n: u8 = 256;` et lisez l’erreur.
> 4.  Changez `{:.2}` en `{:.0}` puis en `{:.5}`. Que devient `3.14159` ?

## Créez-le

> **Créez-le.**
>
> Écrivez un programme qui convertit une température de Celsius en Fahrenheit. Utilisez
> `f = c * 9.0 / 5.0 + 32.0`. Affichez `100 C = 212 F`, en utilisant des variables pour les deux
> nombres.
>
> Indice : utilisez `f64` et écrivez les nombres avec un point décimal (`9.0`, et non `9`), parce
> que Rust ne mélange pas les entiers et les flottants.

## Testez-vous

> **Testez-vous.**
>
> 1.  Quel mot-clé vous permet de changer une variable ?
> 2.  Quelle est la différence entre `mut` et le masquage ? Quand utiliseriez-vous le masquage ?
> 3.  Quel est le type de `let x = 2.5;` ? Quel est le type de `let y = 7;` ?
> 4.  `let total: i32 = 5 + 2.5;` compilera-t-il ? Pourquoi ou pourquoi pas ?
> 5.  *[Chapitre 1](01-hello-cargo.md) :* Quelle commande vérifie votre code sans produire de
>     programme ?
> 6.  Que fait `{:?}` dans `println!` ?
>
> [Les réponses se trouvent à la fin du livre.](answers.md#answers-02-values-and-variables)

> **En résumé.**
>
> - `let` crée une variable. Elle est fixe sauf si vous ajoutez `mut`.
> - Le masquage crée une nouvelle variable avec un ancien nom, et peut changer le type.
> - Les entiers (`i32`, `u8`…), les flottants (`f64`), `bool`, `char`, les tuples et les tableaux
>   sont les types de base.
> - Rust ne mélange jamais tout seul les types de nombres. Utilisez `as` et sachez ce que vous
>   perdez.
> - `{}` affiche du texte simple. `{:?}` affiche une forme de débogage.
