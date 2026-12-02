<!-- i18n: source=73d54996 status=draft -->

# Fermetures et itérateurs

<div class="lede">

Les boucles avec compteurs et les `if` fonctionnent, et beaucoup de programmeurs Rust préfèrent un
style plus court : décrire ce qui doit arriver à une liste, étape par étape, et laisser Rust faire
la boucle. Ce style repose sur deux idées : de petites fonctions sans nom, appelées fermetures, et
les itérateurs.

</div>

> **Ce que vous allez apprendre.**
>
> - Ce qu’est une fermeture, et comment elle peut utiliser les variables qui l’entourent.
> - Ce qu’est un itérateur, et comment `map`, `filter`, `sum` et `collect` s’assemblent.
> - Pourquoi le code à base d’itérateurs est paresseux.
> - La différence entre `iter()`, `iter_mut()` et `into_iter()`.

## Les fermetures

Une **fermeture** (closure) est une petite fonction écrite au milieu d’autre code, sans nom. Ses
paramètres se placent entre deux barres verticales `| |`, et son corps suit.

**src/main.rs**

``` rust
fn main() {
    let add = |a, b| a + b;
    let double = |x: i32| x * 2;

    println!("{}", add(2, 3));
    println!("{}", double(21));
}
```

**Sortie**

``` text
5
42
```

Vous pouvez omettre les types, parce que Rust les déduit de la façon dont la fermeture est utilisée.
Pour écrire plus d’une ligne, utilisez des accolades, comme pour une fonction.

Une fermeture peut aussi **utiliser les variables qui l’entourent**. Une fonction ordinaire ne le
peut pas.

**src/main.rs**

``` rust
fn main() {
    let factor = 3;
    let times_factor = |x: i32| x * factor;

    println!("{}", times_factor(5));
    println!("{}", times_factor(10));
}
```

**Sortie**

``` text
15
30
```

La fermeture *capture* `factor` en l’empruntant, donc les règles habituelles s’appliquent : tant que
la fermeture existe, `factor` ne peut pas être modifié. Si vous voulez que la fermeture prenne la
possession (ownership) de ce qu’elle capture, placez le mot `move` avant les barres. Vous en aurez
surtout besoin quand vous lancerez des fils d’exécution (threads), nous le laissons donc pour plus
tard.

Vous passez en général les fermetures à d’autres fonctions qui ont besoin d’un peu de comportement
de votre part. Les plus connues sont les méthodes d’itérateur de la section suivante.

## Les itérateurs

Un **itérateur** est quelque chose qui vous donne des éléments un par un. Vous en utilisez déjà un
dans `for x in &v`. La boucle `for` demande l’élément suivant à l’itérateur jusqu’à ce qu’il n’y en
ait plus.

Les itérateurs ont de nombreuses méthodes utiles. Voici le schéma le plus courant en Rust, une
*chaîne* (pipeline) : partir de quelques éléments, les transformer étape par étape, et rassembler le
résultat (Figure 15).

<figure>
<img src="figures/iterator.svg"
alt="Figure 15. Une chaîne d’itérateurs. Chaque étape fait une petite chose. Rien ne s’exécute tant que collect ne demande pas les résultats." />
<figcaption aria-hidden="true"><strong>Figure 15.</strong> Une chaîne d’itérateurs. Chaque étape
fait une petite chose. Rien ne s’exécute tant que collect ne demande pas les résultats.</figcaption>
</figure>

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    let result: Vec<i32> = numbers
        .iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * 10)
        .collect();

    println!("{:?}", result);
}
```

**Sortie**

``` text
[20, 40, 60]
```

Lisez-la depuis le haut comme une phrase : *prendre les nombres, garder les pairs, multiplier chacun
par dix, rassembler dans une liste.*

- `.iter()` démarre un itérateur qui **emprunte** chaque élément (donc chaque `n` est un `&i32`).
- `.filter(|n| ...)` garde les éléments pour lesquels la fermeture renvoie `true`. Ici, `n` est un
  `&&i32`. Le `*n` retire un `&`, et Rust peut encore utiliser un `&i32` avec `%`. Pour obtenir le
  nombre tout simple, écrivez `**n`, comme le fait l’exemple suivant.
- `.map(|n| n * 10)` transforme chaque élément en autre chose.
- `.collect()` rassemble les résultats dans une nouvelle collection. L’annotation de type `Vec<i32>`
  lui dit laquelle.

Voici d’autres méthodes que vous utiliserez tout le temps :

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![4, 8, 15, 16, 23, 42];

    let total: i32 = numbers.iter().sum();
    let how_many = numbers.iter().filter(|n| **n > 10).count();
    let first_big = numbers.iter().find(|n| **n > 10);
    let any_odd = numbers.iter().any(|n| n % 2 == 1);
    let all_pos = numbers.iter().all(|n| *n > 0);

    println!("total = {total}");
    println!("over ten: {how_many}");
    println!("first over ten: {:?}", first_big);
    println!("any odd? {any_odd}, all positive? {all_pos}");

    for (i, n) in numbers.iter().enumerate().take(2) {
        println!("item {i} is {n}");
    }

    let names = ["Ada", "Grace"];
    let ages = [36, 45];
    for (name, age) in names.iter().zip(ages.iter()) {
        println!("{name} is {age}");
    }
}
```

**Sortie**

``` text
total = 108
over ten: 4
first over ten: Some(15)
any odd? true, all positive? true
item 0 is 4
item 1 is 8
Ada is 36
Grace is 45
```

`sum` additionne tout. `count` compte. `find` donne la première correspondance, sous la forme d’une
valeur `Option` parce qu’il peut ne pas y en avoir. `any` et `all` répondent à des questions par oui
ou par non. `enumerate` associe chaque élément à sa position, et `zip` parcourt deux listes côte à
côte. `take(2)` s’arrête après deux éléments.

### Les itérateurs sont paresseux

Les méthodes comme `map` et `filter` ne font aucun travail quand vous les appelez. Elles
construisent un *plan*. Le travail n’a lieu que lorsque quelque chose demande des résultats, comme
`collect`, `sum` ou une boucle `for`.

> **Prédisez d'abord.**
>
> Ce programme crée un itérateur avec un `println!` à l’intérieur, puis affiche « before collect »,
> puis rassemble les résultats. Dans quel ordre les lignes apparaissent-elles ?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    let it = v.iter().map(|x| {
        println!("visiting {x}");
        x * 2
    });
    println!("before collect");
    let out: Vec<i32> = it.collect();
    println!("{:?}", out);
}
```

**Sortie**

``` text
before collect
visiting 1
visiting 2
visiting 3
[2, 4, 6]
```

Rien n’a été visité avant `collect`. La paresse est une bonne chose : une chaîne fait un seul
passage sur les données et ne crée aucune liste temporaire entre les étapes. Dans une compilation en
mode release (release), elle va donc en général à peu près aussi vite que la boucle que vous auriez
écrite à la main.

## Trois façons de démarrer un itérateur

La façon dont un itérateur traite les éléments compte pour la possession. Il y a trois départs
courants :

| Méthode                                       | Ce qu’elle vous donne                           | La liste ensuite |
|-----------------------------------------------|-------------------------------------------------|------------------|
| `.iter()`                                     | `&T` : un emprunt de chaque élément             | Toujours à vous  |
| `.iter_mut()`                                 | `&mut T` : un emprunt mutable de chaque élément | Toujours à vous  |
| `.into_iter()` sur un `Vec` que vous possédez | `T` : chaque élément lui-même                   | **Consommée**    |

(`.into_iter()` sur une liste *empruntée*, comme dans `for x in &v`, donne des `&T` et laisse la
liste tranquille.) Utilisez `.iter()` sauf si vous avez une raison de faire autrement. `into_iter()`
sert quand vous voulez sortir les éléments, par exemple pour déplacer des `String` dans une nouvelle
liste. Ensuite, l’ancienne liste a disparu, et c’est le même déplacement que celui que vous avez
appris au [chapitre 4](04-ownership.md) :

**src/main.rs**

``` rust
fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
    println!("{:?}", upper);
    println!("{:?}", names);
}
```

**Ce que dit le compilateur**

``` text
error[E0382]: borrow of moved value: `names`
 --> src/main.rs:5:22
  |
2 |     let names = vec![String::from("Ada"), String::from("Grace")];
  |         ----- move occurs because `names` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
  |                                    ----------- `names` moved due to this method call
4 |     println!("{:?}", upper);
5 |     println!("{:?}", names);
  |                      ^^^^^ value borrowed here after move
```

Le compilateur désigne même le coupable avec la note *moved due to this method call* (« déplacé à
cause de cet appel de méthode »). La correction consiste à utiliser `.iter()` et
`.map(|n| n.to_uppercase())`, qui ne font qu’emprunter chaque nom.

## Trier avec une fermeture

Le tri est un bon endroit pour utiliser une fermeture :

**src/main.rs**

``` rust
fn main() {
    let mut words = vec!["pear", "fig", "banana", "kiwi"];

    words.sort();
    println!("{:?}", words);

    words.sort_by_key(|w| w.len());
    println!("{:?}", words);

    words.sort_by(|a, b| b.cmp(a));
    println!("{:?}", words);
}
```

**Sortie**

``` text
["banana", "fig", "kiwi", "pear"]
["fig", "kiwi", "pear", "banana"]
["pear", "kiwi", "fig", "banana"]
```

`sort_by_key` trie selon une valeur que la fermeture calcule. Les clés égales gardent leur ordre
d’origine (donc `kiwi` reste avant `pear`). `sort_by` vous donne deux éléments à comparer, et
`b.cmp(a)` inverse l’ordre.

> **Vous venez d'un autre langage ?.**
>
> - **Python :** `filter(...).map(...)` ressemble à une chaîne de générateurs ou à une compréhension
>   de liste : `[n * 10 for n in numbers if n % 2 == 0]`.
> - **JavaScript :** `.iter().filter().map().collect()` correspond à `array.filter().map()`. La
>   différence : en Rust, c’est paresseux et cela ne crée aucun tableau temporaire.
> - **Java :** c’est l’API `Stream`. **C# :** c’est LINQ. **C++ :** ce sont les ranges.

## Remettez les lignes dans l’ordre

> **Remettez les lignes dans l'ordre.**
>
> Ce programme met chaque nombre au carré et affiche le total. Remettez les lignes dans l’ordre.
>
> ``` text
>     println!("{total}");
>         .map(|n| n * n)
> fn main() {
>     let total: i32 = numbers
>     let numbers = vec![1, 2, 3];
>         .iter()
> }
>         .sum();
> ```

## Essayez

> **Essayez.**
>
> 1.  Changez le filtre de la première chaîne pour garder les nombres supérieurs à 3.
> 2.  Transformez une liste de mots en une liste de leurs longueurs, avec `.map(|w| w.len())`.
> 3.  Utilisez `.iter().max()` et `.iter().min()` sur une liste. Quel type renvoient-ils ?
>     Pourquoi ?
> 4.  Réécrivez une boucle `for` d’un chapitre précédent sous la forme d’une chaîne d’itérateurs.

## Créez-le

> **Créez-le.**
>
> Avec `let text = "the quick brown fox jumps over the lazy dog";`, écrivez un programme qui
> affiche :
>
> 1.  le nombre de mots de plus de 3 lettres,
> 2.  le mot le plus long, avec `.split_whitespace().max_by_key(|w| w.len())`,
> 3.  un `Vec<String>` contenant les mots en majuscules.

## Testez-vous

> **Testez-vous.**
>
> 1.  Que signifie `|a, b| a + b` ?
> 2.  Pourquoi une fermeture peut-elle utiliser une variable définie à l’extérieur, alors qu’une
>     fonction ne le peut pas ?
> 3.  Que veut dire *paresseux* pour les itérateurs ? Quand le travail a-t-il lieu ?
> 4.  Quelle est la différence entre `.iter()` et `.into_iter()` pour un `Vec<String>` ?
> 5.  Que doit savoir `.collect()`, et comment le lui dites-vous ?
> 6.  *[Chapitre 9](09-errors.md) :* Que fait `?` sur un `Err` ?
> 7.  *[Chapitre 8](08-collections.md) :* Que renvoie `get` ?
>
> [Les réponses se trouvent à la fin du livre.](answers.md#answers-11-closures-and-iterators)

> **En résumé.**
>
> - Une fermeture est une petite fonction sans nom : `|x| x * 2`. Elle peut utiliser les variables
>   qui l’entourent.
> - Une chaîne d’itérateurs commence par `.iter()`, transforme les éléments avec `map` et `filter`,
>   et se termine par `collect`, `sum` ou une méthode du même genre.
> - Les itérateurs sont paresseux : un seul passage, aucune liste temporaire, et en mode release en
>   général aussi rapides qu’une boucle écrite à la main.
> - `.iter()` emprunte, `.iter_mut()` emprunte de façon mutable, `.into_iter()` prend les éléments
>   et consomme la liste.
