<!-- i18n: source=71eff349 status=draft -->

# Fonctions et flux de contrôle

<div class="lede">

Vous savez maintenant stocker des valeurs. Ce chapitre explique comment en faire quelque chose :
regrouper des étapes dans des fonctions, faire des choix avec `if` et répéter un travail avec des
boucles. Il enseigne aussi l’idée qui surprend le plus les nouveaux venus : en Rust, presque tout
est une expression.

</div>

> **Ce que vous allez apprendre.**
>
> - Comment écrire une fonction avec des paramètres et une valeur de retour.
> - La différence entre une instruction et une expression.
> - `if`, `loop`, `while` et `for`.
> - Pourquoi un point-virgule égaré peut casser une fonction.

## Les fonctions

Vous avez déjà écrit une fonction : `main`. En voici une deuxième.

**src/main.rs**

``` rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let total = add(2, 3);
    println!("2 + 3 = {total}");
}
```

**Sortie**

``` text
2 + 3 = 5
```

Lisez la première ligne par morceaux :

- `fn add` veut dire « une fonction nommée `add` ».
- `(a: i32, b: i32)` liste les *paramètres*. Chacun a un nom et un type. Rust vous oblige toujours à
  écrire les types ici.
- `-> i32` dit que la fonction *renvoie* un `i32`.
- Le corps est `a + b`. Il n’y a ni `return` ni point-virgule. C’est voulu, et la section suivante
  explique pourquoi.

Une fonction qui ne renvoie rien n’a pas de `->`. Vous l’avez vu avec `main`.

## Instructions et expressions

Rust a deux sortes de lignes.

- Une **instruction** fait quelque chose et ne donne aucune valeur. `let x = 5;` est une
  instruction.
- Une **expression** calcule une valeur. `a + b` est une expression. `5` aussi. Un appel comme
  `add(2, 3)` aussi.

Un bloc `{ ... }` est lui aussi une expression. Sa valeur est celle de sa dernière ligne, **si cette
ligne n’a pas de point-virgule**.

**src/main.rs**

``` rust
fn main() {
    let y = {
        let x = 3;
        x + 1
    };
    println!("y is {y}");
}
```

**Sortie**

``` text
y is 4
```

Le bloc interne crée `x`, et sa dernière ligne `x + 1` n’a pas de point-virgule, donc la valeur du
bloc est `4`. Cette valeur va dans `y`. Le corps d’une fonction est un bloc, donc la dernière
expression sans point-virgule est la valeur que la fonction renvoie. C’est pourquoi `a + b`
fonctionnait plus haut.

### Le piège du point-virgule

Ajouter un point-virgule transforme une expression en instruction, et une instruction n’a pas de
valeur.

> **Prédisez d'abord.**
>
> Cette version de `add_one` a un point-virgule après `x + 1`. Compilera-t-elle ? Que dira le
> compilateur ?

**src/main.rs**

``` rust
fn add_one(x: i32) -> i32 {
    x + 1;
}

fn main() {
    println!("{}", add_one(1));
}
```

**Ce que dit le compilateur**

``` text
error[E0308]: mismatched types
 --> src/main.rs:1:23
  |
1 | fn add_one(x: i32) -> i32 {
  |    -------            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     x + 1;
  |          - help: remove this semicolon to return this value
```

La fonction a promis un `i32` et a renvoyé `()`, le nom que Rust donne à « rien ». Le compilateur
désigne le point-virgule et vous dit de le supprimer. C’est l’une des erreurs de débutant les plus
courantes, et vous la reconnaissez maintenant au premier coup d’œil.

Vous pouvez aussi quitter une fonction plus tôt avec `return`. Utilisez-le quand vous voulez vous
arrêter au milieu :

**src/main.rs**

``` rust
fn sign(n: i32) -> &'static str {
    if n < 0 {
        return "negative";
    }
    if n == 0 {
        return "zero";
    }
    "positive"
}

fn main() {
    println!("{}", sign(-4));
    println!("{}", sign(0));
    println!("{}", sign(9));
}
```

**Sortie**

``` text
negative
zero
positive
```

Ignorez `&'static str` pour l’instant : c’est le type d’un texte écrit entre guillemets dans le
code. Vous le rencontrerez en détail dans les deux chapitres suivants.

## Faire des choix avec if

**src/main.rs**

``` rust
fn main() {
    let temperature = 18;

    if temperature > 25 {
        println!("hot");
    } else if temperature > 15 {
        println!("mild");
    } else {
        println!("cold");
    }
}
```

**Sortie**

``` text
mild
```

Deux règles diffèrent de beaucoup de langages :

1.  Vous n’avez pas besoin de parenthèses autour de la condition.
2.  La condition doit être un `bool`. Rust ne traite pas un nombre comme vrai ou faux.

**src/main.rs**

``` rust
fn main() {
    let n = 3;
    if n {
        println!("yes");
    }
}
```

**Ce que dit le compilateur**

``` text
error[E0308]: mismatched types
 --> src/main.rs:3:8
  |
3 |     if n {
  |        ^ expected `bool`, found integer
```

Comme `if` est une expression, il peut donner une valeur. Chaque branche doit avoir le même type :

**src/main.rs**

``` rust
fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {kind}");
}
```

**Sortie**

``` text
7 is odd
```

Le signe `%` donne le reste de la division. Un `if` qui donne une valeur fait le travail de
l’opérateur ternaire `? :` d’autres langages. C’est simplement un `if` ordinaire.

## Répéter un travail

Rust a trois boucles.

**`loop`** répète indéfiniment, jusqu’à ce que vous fassiez `break`. Vous pouvez donner une valeur à
`break`, et la boucle est alors elle aussi une expression.

**src/main.rs**

``` rust
fn main() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 4 {
            break count * 10;
        }
    };
    println!("result is {result}");
}
```

**Sortie**

``` text
result is 40
```

`count += 1` est un raccourci pour `count = count + 1`.

**`while`** répète tant qu’une condition est vraie.

**src/main.rs**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}...");
        n -= 1;
    }
    println!("liftoff");
}
```

**Sortie**

``` text
3...
2...
1...
liftoff
```

**`for`** parcourt les éléments de quelque chose. C’est la boucle que vous utiliserez le plus.

**src/main.rs**

``` rust
fn main() {
    for i in 1..4 {
        println!("i = {i}");
    }

    let names = ["Ada", "Grace", "Linus"];
    for name in names {
        println!("hello, {name}");
    }

    for i in (1..=3).rev() {
        println!("down: {i}");
    }
}
```

**Sortie**

``` text
i = 1
i = 2
i = 3
hello, Ada
hello, Grace
hello, Linus
down: 3
down: 2
down: 1
```

`1..4` est un *intervalle* (range) : il commence à 1 et s’arrête **avant** 4. `1..=3` inclut le
dernier nombre. `.rev()` parcourt à l’envers. Quand vous parcourez les éléments eux-mêmes, comme
dans `for name in names`, il n’y a pas d’indice qui risque d’être faux.

`continue` saute le reste de ce tour et passe au suivant. `break` quitte la boucle.

## Tout assembler

Ce programme affiche un nombre, ou un mot pour les nombres divisibles par 3 ou par 5. Il utilise une
fonction, une boucle et une suite de `if`.

**src/main.rs**

``` rust
fn label(n: u32) -> String {
    if n % 15 == 0 {
        String::from("fizzbuzz")
    } else if n % 3 == 0 {
        String::from("fizz")
    } else if n % 5 == 0 {
        String::from("buzz")
    } else {
        n.to_string()
    }
}

fn main() {
    for n in 1..=15 {
        println!("{}", label(n));
    }
}
```

**Sortie**

``` text
1
2
fizz
4
buzz
fizz
7
8
fizz
buzz
11
fizz
13
14
fizzbuzz
```

La fonction renvoie une valeur de type `String`, une chaîne de caractères possédée (owned) qui peut
être créée à l’exécution. (`String::from("fizz")` en crée une à partir d’un littéral entre
guillemets.) Nous expliquerons au [chapitre 4](04-ownership.md) pourquoi il existe deux sortes de
texte. Pour l’instant, remarquez que chaque branche du `if` renvoie une `String`, et qu’aucune ne se
termine par un point-virgule.

## Les commentaires

Tout ce qui suit `//` est ignoré par le compilateur. Utilisez les commentaires pour dire
**pourquoi**, et non quoi.

**src/main.rs**

``` rust
fn main() {
    // This line is a comment.
    let seconds = 90; // and so is this part
    println!("{seconds}");
}
```

**Sortie**

``` text
90
```

## Remettez les lignes dans l’ordre

> **Remettez les lignes dans l'ordre.**
>
> Ces lignes forment un programme qui affiche `3`, `2`, `1`, puis `go!`. Remettez-les dans le bon
> ordre.
>
> ``` text
>         n -= 1;
>     println!("go!");
>     while n > 0 {
> fn main() {
>     }
>         println!("{n}");
> }
>     let mut n = 3;
> ```

## Essayez

> **Essayez.**
>
> 1.  Dans le programme fizzbuzz, changez la boucle en `1..=30`.
> 2.  Faites aussi renvoyer `"bang"` à `label` pour les nombres divisibles par 7.
> 3.  Mettez un point-virgule après la dernière expression de `label` et lisez l’erreur.
> 4.  Écrivez une boucle `for` qui affiche les nombres pairs de 2 à 10. Utilisez `.step_by(2)` :
>     `for i in (2..=10).step_by(2)`.

## Créez-le

> **Créez-le.**
>
> Écrivez une fonction `fn is_leap(year: u32) -> bool`. Une année est bissextile si elle est
> divisible par 4, sauf les années divisibles par 100, à moins qu’elles ne soient aussi divisibles
> par 400. Affichez ensuite si chaque année de 1896 à 1912 est bissextile.
>
> Indice : vous pouvez combiner des conditions avec `&&` (et), `||` (ou) et `!` (non).

## Testez-vous

> **Testez-vous.**
>
> 1.  Une fonction se termine par `a * b;`, avec un point-virgule, et déclare `-> i32`. Que dit le
>     compilateur, et quelle est la correction ?
> 2.  Quelle est la valeur de ce bloc ? `{ let a = 2; a + 1 }`
> 3.  `for i in 1..5` inclut-il 5 ?
> 4.  Pourquoi Rust refuse-t-il `if 1 { ... }` ?
> 5.  *[Chapitre 2](02-values-and-variables.md) :* Que fait `let x = 5;` suivi de `let x = "five";`,
>     et pourquoi cela fonctionne-t-il ?
> 6.  *[Chapitre 2](02-values-and-variables.md) :* Comment créez-vous une variable que vous pouvez
>     changer ?
>
> [Les réponses se trouvent à la fin du livre.](answers.md#answers-03-functions-and-control-flow)

> **En résumé.**
>
> - Une fonction liste des paramètres typés et `->` un type de retour. La dernière expression, sans
>   point-virgule, est sa valeur.
> - Un point-virgule transforme une expression en instruction, qui n’a pas de valeur.
> - Les conditions de `if` doivent être des `bool`, et `if` lui-même peut donner une valeur.
> - `loop`, `while` et `for` répètent un travail. `for` sur un intervalle est le choix habituel.
