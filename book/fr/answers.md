# Réponses

<a id="answers-01-hello-cargo"></a>

## Chapitre 1: Bonjour, Cargo

1.  `rustc` est le compilateur pour un seul fichier. `cargo` est l’outil de compilation : il crée
    des projets, lance `rustc` pour vous, télécharge des bibliothèques et exécute les tests.
2.  `cargo check`.
3.  Que c’est une macro, et non une fonction ordinaire.
4.  Ligne 7, colonne 5 de `src/main.rs`.
5.  Rust vérifie un programme avant son exécution, pour qu’une erreur vous coûte quelques secondes
    maintenant plutôt qu’un plantage plus tard. S’il y a une erreur, il n’y a pas de programme à
    lancer.

<a id="answers-02-values-and-variables"></a>

## Chapitre 2: Valeurs et variables

1.  `mut`, comme dans `let mut x = 1;`.
2.  `mut` permet à une variable de changer de valeur, et le type reste le même. Le masquage crée une
    nouvelle variable avec le même nom, donc le type peut changer. Utilisez le masquage pour
    transformer une valeur en une autre forme, par exemple du texte en nombre.
3.  `x` est `f64`. `y` est `i32`.
4.  Non. `5` est un entier et `2.5` est un flottant, et Rust ne les mélange pas. Écrivez
    `let total: f64 = 5.0 + 2.5;` pour que les nombres et le type déclaré soient tous des flottants.
5.  `cargo check`.
6.  Il affiche une valeur au format de débogage, qui fonctionne pour les tuples, les tableaux et
    beaucoup d’autres types.

**Remettez les lignes dans l’ordre.** `width` et `height` viennent avant `area`, parce que `area`
les utilise. Tout le reste se place entre `fn main() {` et `}`.

``` rust
fn main() {
    let width = 3;
    let height = 4;
    let area = width * height;
    println!("area = {area}");
}
```

**Sortie**

``` text
area = 12
```

<a id="answers-03-functions-and-control-flow"></a>

## Chapitre 3: Fonctions et flux de contrôle

1.  Le compilateur dit `mismatched types` : il attendait `i32` et a trouvé `()`. Supprimez le
    point-virgule pour que `a * b` soit l’expression renvoyée.
2.  `3`. La dernière ligne n’a pas de point-virgule, c’est donc la valeur du bloc.
3.  Non. L’intervalle `1..5` s’arrête avant 5. Utilisez `1..=5` pour l’inclure.
4.  La condition d’un `if` doit être un `bool`. Rust ne traite pas les nombres comme vrai ou faux,
    donc une erreur comme `if x = 5` ne peut pas passer inaperçue.
5.  Il masque `x` : le second `let` crée une nouvelle variable, et l’ancienne est cachée. Cela
    fonctionne parce que le masquage crée une nouvelle variable, qui a le droit d’avoir un autre
    type.
6.  Écrivez `let mut x = ...;`.

**Remettez les lignes dans l’ordre.**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}");
        n -= 1;
    }
    println!("go!");
}
```

**Sortie**

``` text
3
2
1
go!
```

<a id="answers-04-ownership"></a>

## Chapitre 4: La possession

1.  Chaque valeur a un propriétaire. Il n’y a qu’un seul propriétaire à la fois. Quand le
    propriétaire sort de la portée, la valeur est détruite.
2.  Vous pouvez encore utiliser `a` si son type est `Copy`, comme un entier, un nombre à virgule
    flottante, un `bool` ou un `char`. Vous ne le pouvez pas si le type possède des données sur le
    tas, comme `String`, car la valeur a été déplacée vers `b`.
3.  `.clone()` fait une copie complète et indépendante, données du tas comprises. Un déplacement ne
    fait que changer le propriétaire et ne copie aucune donnée du tas.
4.  Quand son propriétaire sort de la portée, c’est-à-dire à l’accolade fermante du bloc où vit le
    propriétaire. Si la valeur a été déplacée, c’est la portée du nouveau propriétaire qui décide.
5.  La valeur `String` est déplacée dans la fonction. `name` ne peut plus être utilisé dans `main`,
    et le texte est détruit à la fin de `takes`, sauf s’il est renvoyé.
6.  `()`, qui veut dire « rien ». Le point-virgule transforme la dernière ligne en instruction.

**Remettez les lignes dans l’ordre.** `a` doit exister avant d’être cloné, et `b` doit exister (et
être `mut`) avant `push`.

``` rust
fn main() {
    let a = String::from("hi");
    let mut b = a.clone();
    b.push('!');
    println!("{a} {b}");
}
```

**Sortie**

``` text
hi hi!
```

<a id="answers-05-borrowing"></a>

## Chapitre 5: Références et emprunt

1.  `&` est un emprunt en lecture seule, et il peut y en avoir plusieurs. `&mut` vous permet de
    modifier la valeur, et il ne peut y en avoir qu’un seul à la fois, sans aucun `&` vivant en même
    temps.
2.  À tout moment, vous pouvez avoir plusieurs lecteurs (`&`) ou un seul rédacteur (`&mut`), jamais
    les deux.
3.  `first` est un lecteur, `push` est un rédacteur, et `first` est utilisé après le début du
    rédacteur. `push` peut déplacer les données, ce qui laisserait `first` pointer vers de la
    mémoire libérée.
4.  `&str`, une référence vers du texte qui vit à l’intérieur du programme.
5.  Un paramètre `&str` accepte les littéraux de chaîne, les tranches de chaînes et les valeurs
    `String` entières (empruntées avec `&`). Un paramètre `&String` n’accepte qu’une valeur
    `String`.
6.  La valeur `String` a été déplacée de `a` vers `b`. `b` en est maintenant le propriétaire, et `a`
    n’est plus valide.
7.  `()`, car le point-virgule en fait une instruction. C’est une erreur de type quand la fonction
    avait promis autre chose.

**Remettez les lignes dans l’ordre.** La fonction vient en premier. Dans `main`, `text` doit être
déclaré avec `mut` avant d’être prêté avec `&mut`.

``` rust
fn add_world(s: &mut String) {
    s.push_str(" world");
}

fn main() {
    let mut text = String::from("hello");
    add_world(&mut text);
    println!("{text}");
}
```

**Sortie**

``` text
hello world
```

<a id="answers-06-structs-and-methods"></a>

## Chapitre 6: Structures et méthodes

1.  Une méthode a `self` (sous une forme ou une autre) comme premier paramètre et s’appelle avec un
    point, comme `r.area()`. Une fonction associée n’a pas de `self` et s’appelle avec `::`, comme
    `Rectangle::new(3, 4)`.
2.  `&self` emprunte pour lire, `&mut self` emprunte pour modifier, et `self` prend la possession :
    l’appelant ne peut donc plus utiliser la valeur ensuite.
3.  `#[derive(Debug)]`.
4.  Non. Soit toute la variable est `mut`, soit elle ne l’est pas.
5.  `grow` a besoin d’une référence mutable, ce qui demande `let mut big`. Avec un simple `let`, la
    variable est en lecture seule.
6.  Elle est déplacée dans la fonction, et votre variable ne peut plus être utilisée, sauf si la
    structure est `Copy` ou si la fonction la rend.

**Remettez les lignes dans l’ordre.** La structure vient d’abord, puis son `impl`, puis `main`.

``` rust
struct Counter {
    count: u32,
}

impl Counter {
    fn increment(&mut self) {
        self.count += 1;
    }
}

fn main() {
    let mut c = Counter { count: 0 };
    c.increment();
    println!("{}", c.count);
}
```

**Sortie**

``` text
1
```

<a id="answers-07-enums-and-match"></a>

## Chapitre 7: Énumérations, Option et match

1.  Chaque valeur possible doit avoir une branche, sinon le code ne compile pas. C’est utile parce
    que, quand vous ajoutez une variante plus tard, le compilateur vous montre chaque `match` à
    mettre à jour.
2.  `Some(5)` est une boîte qui contient le nombre 5. `None` est une boîte vide. Les deux ont le
    type `Option<i32>`.
3.  Ce sont des types différents. La valeur `Option` peut être vide, et Rust vous oblige à décider
    quoi faire dans ce cas avant de pouvoir utiliser le nombre qu’elle contient.
4.  Quand un seul motif vous intéresse et que vous voulez ignorer le reste.
5.  « Tout le reste ». Il correspond à toutes les valeurs et ne les lie à aucun nom.
6.  `&self` emprunte la valeur pour la lire. `&mut self` l’emprunte pour la modifier.
7.  Une seule, et aucune référence `&` ne peut exister en même temps.

**Remettez les lignes dans l’ordre.**

``` rust
enum Light { Red, Green }

fn name(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        _ => "go",
    }
}

fn main() {
    println!("{}", name(Light::Red));
    println!("{}", name(Light::Green));
}
```

**Sortie**

``` text
stop
go
```

<a id="answers-08-collections"></a>

## Chapitre 8: Collections : Vec, String et HashMap

1.  `v.get(i)` renvoie une valeur `Option` : `Some(&item)` ou `None`. `v[i]` renvoie l’élément, ou
    panique si `i` est hors des limites.
2.  Une boucle `for` sur un `Vec` par valeur le prend (un déplacement). Écrivez `for x in &v` pour
    l’emprunter à la place.
3.  Le texte est en UTF-8, et un caractère peut occuper plusieurs octets : un simple indice ne
    désignerait donc pas un caractère. Utilisez plutôt `.chars()`, ou un intervalle d’octets si vous
    êtes sûr de vous.
4.  Elle ajoute un au compteur de `word`, en partant de zéro si le mot est nouveau.
5.  Une `HashMap` n’a pas d’ordre fixe, donc l’affichage pourrait changer d’une exécution à l’autre.
6.  `Some(value)` et `None`.
7.  `push` peut déplacer les éléments vers un bloc de mémoire plus grand, et la référence pourrait
    alors pointer vers de la mémoire libérée. Rust impose la règle du lecteur et du rédacteur à la
    compilation.

**Remettez les lignes dans l’ordre.**

``` rust
fn main() {
    let mut passed = Vec::new();
    for s in [30, 80, 55, 10] {
        if s > 50 {
            passed.push(s);
        }
    }
    println!("{}", passed.len());
}
```

**Sortie**

``` text
2
```

<a id="answers-09-errors"></a>

## Chapitre 9: Gérer les erreurs

1.  Une panique sert aux bogues, et elle met fin au programme : un indice au-delà de la fin d’un
    `Vec`. Un `Result` sert aux échecs attendus que l’appelant doit traiter : analyser un texte qui
    n’est pas un nombre.
2.  `Ok(T)` pour la réussite et `Err(E)` pour l’échec.
3.  Sur un `Err`, il renvoie aussitôt cette erreur depuis la fonction courante. Sur un `Ok`, il vous
    donne la valeur qu’il contient et la fonction continue.
4.  `?` a besoin d’un endroit où renvoyer l’erreur. Par défaut, `main` renvoie `()`, qui ne peut pas
    contenir d’erreur. Faites-lui renvoyer un `Result`.
5.  Il convient dans un test, dans une expérience rapide, ou sur un littéral que vous savez valide.
    Il ne convient pas sur une saisie d’utilisateur, le contenu d’un fichier ou des données venues
    du réseau.
6.  `Option` dit « une valeur ou rien » (`Some` / `None`). `Result` dit « une valeur ou une erreur
    qui explique ce qui s’est mal passé » (`Ok` / `Err`).
7.  `None`. La méthode `get` renvoie une valeur `Option`, et il n’y a aucun élément à l’indice 99.

**Remettez les lignes dans l’ordre.**

``` rust
use std::num::ParseIntError;

fn double(text: &str) -> Result<i32, ParseIntError> {
    let n: i32 = text.parse()?;
    Ok(n * 2)
}

fn main() {
    println!("{:?}", double("21"));
}
```

**Sortie**

``` text
Ok(42)
```

<a id="answers-10-traits-and-generics"></a>

## Chapitre 10: Traits et génériques, en douceur

1.  `T` représente n’importe quel type. `: PartialOrd` le restreint aux types qui se comparent avec
    `<` et `>`, ce qui permet à la fonction d’en comparer deux.
2.  Une liste nommée de méthodes qu’un type promet de fournir, pour qu’on puisse écrire du code
    destiné à « tout type qui a celles-ci ».
3.  `Debug` affiche une forme destinée aux programmeurs (`{:?}`), et vous pouvez la dériver.
    `Display` affiche la forme destinée aux utilisateurs (`{}`), et vous devez l’écrire vous-même.
4.  La structure est copiée à l’affectation et au passage à une fonction, au lieu d’être déplacée,
    donc l’ancienne variable reste utilisable. Tous ses champs doivent aussi être `Copy`.
5.  Elle lui dit à quelles entrées la référence renvoyée emprunte, afin qu’il vérifie que le
    résultat ne leur survit pas. Elle ne change pas la durée pendant laquelle une valeur vit.
6.  Une énumération générique à deux variantes, `Some(T)` et `None`.
7.  Un déplacement change le propriétaire et laisse l’ancienne variable inutilisable. Une copie
    duplique une petite valeur qui vit uniquement sur la pile, et les deux restent utilisables.

**Remettez les lignes dans l’ordre.**

``` rust
trait Area {
    fn area(&self) -> u32;
}

struct Square(u32);

impl Area for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

fn main() {
    let s = Square(4);
    println!("{}", s.area());
}
```

**Sortie**

``` text
16
```

<a id="answers-11-closures-and-iterators"></a>

## Chapitre 11: Fermetures et itérateurs

1.  Une fermeture à deux paramètres, `a` et `b`, qui renvoie leur somme.
2.  Une fermeture capture les variables de l’endroit où elle a été créée, en général en les
    empruntant. Une fonction n’a pas un tel entourage.
3.  Les méthodes comme `map` et `filter` se contentent de construire un plan. Le travail a lieu
    quand quelque chose demande des résultats, comme `collect`, `sum` ou une boucle `for`.
4.  `.iter()` emprunte chaque `String` (`&String`) et laisse la liste tranquille. `.into_iter()`
    sort chaque `String` de la liste et consomme la liste.
5.  Il doit savoir quelle collection construire. Dites-le-lui avec une annotation de type
    (`let v: Vec<i32> = ...`) ou avec le turbofish (`.collect::<Vec<i32>>()`).
6.  Il renvoie aussitôt cette erreur depuis la fonction courante.
7.  Une valeur `Option` : `Some(&item)` si l’indice ou la clé existe, `None` sinon.

**Remettez les lignes dans l’ordre.**

``` rust
fn main() {
    let numbers = vec![1, 2, 3];
    let total: i32 = numbers
        .iter()
        .map(|n| n * n)
        .sum();
    println!("{total}");
}
```

**Sortie**

``` text
14
```

<a id="answers-12-modules-crates-tests"></a>

## Chapitre 12: Modules, crates et tests

1.  Un paquet est ce que Cargo construit : un dossier avec un `Cargo.toml`. Une crate est un
    programme ou une bibliothèque à l’intérieur. Un module est un groupe de code portant un nom, à
    l’intérieur d’une crate.
2.  Privés. Ajoutez `pub` devant un élément pour le rendre visible en dehors du module.
3.  Il fait entrer un nom dans la portée, pour que vous puissiez utiliser un nom court au lieu du
    chemin complet.
4.  `cargo add <name>`.
5.  Il marque du code qui n’est compilé que lorsque vous lancez les tests, pour que les fonctions
    d’aide des tests ne se retrouvent pas dans votre programme normal.
6.  Une condition sur un type générique, comme `T: PartialOrd`, qui dit ce que le type doit savoir
    faire.
7.  Il exécute la chaîne (pipeline) d’itérateurs et rassemble les éléments dans une nouvelle
    collection, comme un `Vec`.

**Remettez les lignes dans l’ordre.**

``` rust
mod greet {
    pub fn hello() -> &'static str {
        "hello"
    }
}

use greet::hello;

fn main() {
    println!("{}", hello());
}
```

**Sortie**

``` text
hello
```

<a id="answers-13-project-wordfreq"></a>

## Chapitre 13: Projet : un compteur de mots

1.  Elle prend un texte et renvoie une valeur, sans fichier ni entrée, donc un test peut l’appeler
    avec une petite chaîne et comparer le résultat. `main` lit des fichiers et affiche, ce qui est
    plus difficile à vérifier.
2.  Elle ne fait que lire le texte. Une `&str` emprunte, donc l’appelant garde la possession et peut
    passer un littéral, une `String` ou une tranche.
3.  Elle départage les égalités. Si deux éléments sont égaux par leur nombre, `then` les compare par
    leur mot à la place.
4.  Tout a fonctionné, et il n’y a aucune valeur à renvoyer. `Ok` est la variante de succès, et `()`
    signifie « rien ».
5.  `fs::read_to_string(path)?` renvoie un `Err`, et `?` renvoie cette erreur depuis `main`, donc le
    programme l’affiche et se termine avec un code d’échec.
6.  Elle peut utiliser la valeur sans la posséder. Le propriétaire la garde, et l’emprunt prend fin
    quand la fonction retourne.
7.  Non. `word` a été déplacé dans la table, donc c’est elle qui le possède maintenant. `String`
    n’est pas `Copy`.
