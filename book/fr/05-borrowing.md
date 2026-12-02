<!-- i18n: source=e6fe90b8 status=draft -->

# Références et emprunt

<div class="lede">

Le chapitre précédent s’est terminé sur un problème : donner une valeur à une fonction, c’est la
perdre. La solution est de laisser la fonction *emprunter* la valeur à la place. L’emprunt obéit à
une règle simple, et la plupart des erreurs d’emprunt que vous verrez viennent du fait de
l’enfreindre.

</div>

> **Ce que vous allez apprendre.**
>
> - Comment `&` permet au code de regarder une valeur sans la posséder.
> - Comment `&mut` permet au code de modifier une valeur empruntée, et pourquoi il ne peut en
>   exister qu’une à la fois.
> - La règle : plusieurs lecteurs, ou un seul rédacteur, jamais les deux.
> - Ce qu’est une tranche, et pourquoi `&str` est le bon type pour les paramètres de texte.

## Emprunter : regarder, ne pas prendre

Une **référence** (reference) est une adresse que vous pouvez suivre pour atteindre une valeur qui
appartient à quelqu’un d’autre. Vous en créez une avec `&`. Créer une référence s’appelle
**emprunter** (borrowing) : comme pour un livre de bibliothèque, vous pouvez vous en servir, et vous
devez le rendre. Il ne vous appartient pas.

Comparez ce programme avec le programme maladroit de la fin du [chapitre 4](04-ownership.md) :

**src/main.rs**

``` rust
fn length(s: &String) -> usize {
    s.len()
}

fn main() {
    let name = String::from("Ada Lovelace");
    let n = length(&name);
    println!("'{name}' has {n} bytes");
}
```

**Sortie**

``` text
'Ada Lovelace' has 12 bytes
```

Deux petites marques font tout le travail. `&name` dans l’appel *prête* `name` à la fonction.
`s: &String` dans la signature dit que le paramètre est une référence vers une valeur `String`.
Quand `length` se termine, `s` sort de la portée, mais elle ne possède pas le texte, donc rien n’est
détruit. Après l’appel, `main` possède toujours `name` et peut l’afficher.

Le mot *emprunter* est exact. Le propriétaire reste le propriétaire pendant tout ce temps.

## Modifier une valeur empruntée

> **Prédisez d'abord.**
>
> Cette fonction essaie d’ajouter un point d’exclamation à la chaîne empruntée. Compilera-t-elle ?

**src/main.rs**

``` rust
fn add_exclaim(s: &String) {
    s.push('!');
}

fn main() {
    let s = String::from("hi");
    add_exclaim(&s);
}
```

**Ce que dit le compilateur**

``` text
error[E0596]: cannot borrow `*s` as mutable, as it is behind a `&` reference
 --> src/main.rs:2:5
  |
2 |     s.push('!');
  |     ^ `s` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
1 | fn add_exclaim(s: &mut String) {
  |                    +++
```

Une référence `&` simple est en lecture seule, de même qu’une variable est figée tant que vous
n’écrivez pas `mut`. Pour modifier une valeur empruntée, il vous faut une **référence mutable**
(mutable reference), `&mut`. La variable, l’appel et le paramètre doivent tous le dire :

**src/main.rs**

``` rust
fn add_exclaim(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut s = String::from("hi");
    add_exclaim(&mut s);
    add_exclaim(&mut s);
    println!("{s}");
}
```

**Sortie**

``` text
hi!!
```

Trois endroits disent `mut` : la variable (`let mut s`), l’appel (`&mut s`) et le paramètre
(`&mut String`). C’est voulu. Celui qui lit le code voit, rien qu’à l’appel, que `s` peut changer.

## La règle : plusieurs lecteurs, ou un seul rédacteur

Voici la règle qui rend les références de Rust sûres. À tout moment, vous pouvez avoir :

- **un nombre quelconque de références `&`** (des lecteurs), **ou**
- **exactement une référence `&mut`** (un rédacteur),

et jamais les deux en même temps.

C’est la même idée qu’un panneau d’affichage. Plusieurs personnes peuvent le lire ensemble. Pendant
que quelqu’un le repeint, personne d’autre ne devrait le lire ni le peindre, car chacun y verrait un
gâchis. Rust vérifie cette règle quand le programme est compilé, donc elle ne coûte jamais rien à
l’exécution.

Enfreignons-la. (Figure 10 montre d’abord l’idée.)

<figure>
<img src="figures/borrow-timeline.svg"
alt="Figure 10. Ce que vous pouvez faire avec v, ligne par ligne. Tant que la référence first est vivante (les deuxième et troisième lignes de l’exemple), v peut être lu mais pas modifié. Après la dernière utilisation de first, v est de nouveau pleinement utilisable." />
<figcaption aria-hidden="true"><strong>Figure 10.</strong> Ce que vous pouvez faire avec v, ligne
par ligne. Tant que la référence first est vivante (les deuxième et troisième lignes de l’exemple),
v peut être lu mais pas modifié. Après la dernière utilisation de first, v est de nouveau pleinement
utilisable.</figcaption>
</figure>

> **Prédisez d'abord.**
>
> `first` est une référence vers le premier élément de `v`. Ensuite `v` change, puis `first` est
> affiché. Cela compilera-t-il ? Si vous pensez que non, quelle ligne le compilateur
> incrimine-t-il ?

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

**Ce que dit le compilateur**

``` text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let first = &v[0];
  |                  - immutable borrow occurs here
4 |     v.push(4);
  |     ^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

Pourquoi est-ce dangereux ? `push` peut avoir besoin de plus de place, et donc déplacer tous les
nombres vers un nouvel endroit de la mémoire et libérer l’ancien. `first` pointerait alors vers de
la mémoire libérée. En C ou en C++, cela compile et plante parfois. En Rust, ce programme ne peut
pas être compilé.

L’erreur raconte de nouveau une histoire en trois lignes : où le lecteur a été créé (ligne 3), où le
rédacteur essaie de commencer (ligne 4), et où le lecteur est **utilisé de nouveau** (ligne 5).
Cette dernière ligne est la plus importante. Un emprunt dure de l’endroit où il est créé jusqu’à sa
**dernière utilisation**, et non jusqu’à la fin du bloc. Déplacez le `println!` au-dessus du `push`
et le programme compile :

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    println!("{first}");
    v.push(4);
    println!("{:?}", v);
}
```

**Sortie**

``` text
1
[1, 2, 3, 4]
```

Deux rédacteurs à la fois enfreignent la même règle :

**src/main.rs**

``` rust
fn main() {
    let mut s = String::from("hi");
    let a = &mut s;
    let b = &mut s;
    a.push('1');
    b.push('2');
}
```

**Ce que dit le compilateur**

``` text
error[E0499]: cannot borrow `s` as mutable more than once at a time
 --> src/main.rs:4:13
  |
3 |     let a = &mut s;
  |             ------ first mutable borrow occurs here
4 |     let b = &mut s;
  |             ^^^^^^ second mutable borrow occurs here
5 |     a.push('1');
  |     - first borrow later used here
```

> **L'image à retenir.**
>
> **Voyez chaque variable comme dotée de permissions.** Une variable possédée et `mut` peut *lire*,
> *écrire* et *posséder*. Tant qu’une référence `&` vers elle est vivante, elle perd le droit
> d’écrire, et le droit de se défaire de la valeur (la déplacer ou la détruire). Tant qu’une
> référence `&mut` est vivante, elle perd tout, jusqu’à ce que cette référence ait fini. Quand la
> dernière utilisation d’une référence est passée, les permissions reviennent.
>
> Cette façon de voir vient d’une recherche menée à l’université Brown, où les lecteurs d’un
> chapitre qui enseignait la possession sous forme de permissions ont obtenu de meilleurs résultats
> à un test sur la possession que les lecteurs du chapitre d’origine (Crichton, Gray et
> Krishnamurthi, 2023). Nous l’utilisons de la même façon dans la figure ci-dessus.

> **Vous venez d'un autre langage ?.**
>
> - **C et C++ :** une référence Rust ressemble à un pointeur ou à une référence C++, sauf qu’elle
>   est toujours valide et que le compilateur vérifie la règle ci-dessus. Les bogues qu’elle évite
>   sont l’invalidation d’itérateur, l’utilisation après libération (use after free) et les courses
>   aux données.
> - **Python, JavaScript, Java :** chaque variable d’objet y est déjà une référence, et n’importe
>   qui peut modifier l’objet à tout moment. Rust vous oblige à dire qui peut changer quoi, et le
>   vérifie.

## Une référence ne peut pas survivre à son propriétaire

Il y a une garantie de plus. Une référence ne peut jamais pointer vers quelque chose qui a été
détruit.

**src/main.rs**

``` rust
fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("{r}");
}
```

**Ce que dit le compilateur**

``` text
error[E0597]: `x` does not live long enough
 --> src/main.rs:5:13
  |
4 |         let x = 5;
  |             - binding `x` declared here
5 |         r = &x;
  |             ^^ borrowed value does not live long enough
6 |     }
  |     - `x` dropped here while still borrowed
7 |     println!("{r}");
  |                - borrow later used here
```

`x` ne vit qu’à l’intérieur des accolades internes. Quand le bloc se termine, la valeur de `x` est
détruite. `r` pointerait alors vers rien. Rust rejette ce programme. En C, il compile et affiche
n’importe quoi, ou plante.

## Les tranches : une fenêtre sur les données

Une **tranche** (slice) est une référence vers une partie d’une séquence. Elle contient un pointeur
vers le début et une longueur, et ne possède rien.

**src/main.rs**

``` rust
fn main() {
    let text = String::from("hello world");
    let hello = &text[0..5];
    let world = &text[6..11];
    println!("{hello}|{world}");

    let numbers = [10, 20, 30, 40, 50];
    let middle = &numbers[1..4];
    println!("{:?}", middle);
}
```

**Sortie**

``` text
hello|world
[20, 30, 40]
```

`&text[0..5]` signifie « les octets de 0 jusqu’à 5, 5 non compris ». Le type de `hello` est `&str` :
*un morceau de texte emprunté*. Le type de `middle` est `&[i32]` : *un morceau emprunté d’un tableau
de `i32`*.

Les tranches corrigent un vrai bogue. Voici une fonction qui trouve le premier mot en renvoyant la
**position** du premier espace :

**src/main.rs**

``` rust
fn first_word_end(s: &String) -> usize {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return i;
        }
    }
    s.len()
}

fn main() {
    let mut s = String::from("hello world");
    let end = first_word_end(&s);
    s.clear();
    println!("end = {end}, but s is now {:?}", s);
}
```

**Sortie**

``` text
end = 5, but s is now ""
```

Le programme compile, et il est faux. `end` est un nombre sans lien avec `s`, il reste donc `5`
après que `s` a été vidée. L’utiliser pour prendre une tranche de `s` ferait paniquer le programme,
car `5` dépasse la fin d’une chaîne vide. Le compilateur ne peut pas savoir que `5` appartient à
`s`. Renvoyez plutôt une tranche :

**src/main.rs**

``` rust
fn first_word(s: &str) -> &str {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    s
}

fn main() {
    let mut s = String::from("hello world");
    let word = first_word(&s);
    s.clear();
    println!("{word}");
}
```

**Ce que dit le compilateur**

``` text
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  --> src/main.rs:13:5
   |
12 |     let word = first_word(&s);
   |                           -- immutable borrow occurs here
13 |     s.clear();
   |     ^^^^^^^^^ mutable borrow occurs here
14 |     println!("{word}");
   |                ---- immutable borrow later used here
```

Maintenant, la même règle que plus haut attrape le bogue. `word` est un lecteur de `s`, et `clear`
est un rédacteur, alors que le lecteur va encore servir. Une erreur qui était silencieuse devient
une erreur de compilation, avec un message qui vous dit pourquoi.

(Dans cette fonction, `&s[..i]` signifie « du début jusqu’à `i` ». Le type de retour `&str` a un
lien caché avec le paramètre : le résultat emprunte à `s`. Le compilateur le renseigne tout seul
dans des cas simples comme celui-ci. Nous en disons plus à l’[annexe D](a4-next-steps.md).)

### Utilisez `&str` pour les paramètres de texte

Les littéraux de chaîne, comme `"hello"`, ont le type `&str` : ce sont des tranches qui pointent
dans le programme lui-même. Leur type complet est `&'static str`, où `'static` signifie que le texte
dure aussi longtemps que le programme. Une fonction qui prend `&str` accepte un littéral, une partie
d’une valeur `String`, et une valeur `String` entière empruntée avec `&` :

**src/main.rs**

``` rust
fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let owned = String::from("rust");
    println!("{}", shout("literal"));
    println!("{}", shout(&owned));
    println!("{}", shout(&owned[0..2]));
}
```

**Sortie**

``` text
LITERAL
RUST
RU
```

Préférez donc `&str` à `&String`, et `&[T]` à `&Vec<T>`, pour les paramètres que vous ne faites que
lire. Votre fonction devient utilisable à plus d’endroits, et cela ne coûte rien.

## Remettez les lignes dans l’ordre

> **Remettez les lignes dans l'ordre.**
>
> Ce programme prête une valeur `String` à une fonction qui ajoute un mot à la fin, puis l’affiche.
> Remettez les lignes dans l’ordre.
>
> ``` text
>     println!("{text}");
> fn main() {
>     s.push_str(" world");
> }
>     add_world(&mut text);
>     let mut text = String::from("hello");
> fn add_world(s: &mut String) {
> }
> ```

## Essayez

> **Essayez.**
>
> 1.  Dans l’exemple `first` et `push`, déplacez `v.push(4)` au-dessus de `let first = &v[0];`. Cela
>     compile-t-il ? Pourquoi ?
> 2.  Créez deux références `&` vers la même `String` en même temps et affichez-les. Cela
>     fonctionne. Pourquoi cela n’enfreint-il pas la règle ?
> 3.  Créez une référence `&` et une référence `&mut` vers la même valeur, puis utilisez les deux.
>     Lisez l’erreur.
> 4.  Passez une tranche d’un tableau à une fonction dont le paramètre est `numbers: &[i32]`.

## Créez-le

> **Créez-le.**
>
> Écrivez `fn longest_word(text: &str) -> &str`, qui renvoie le mot le plus long d’un texte.
> Utilisez `text.split_whitespace()` pour parcourir les mots. Appelez-la ensuite sur un littéral et
> sur une `String`.
>
> Écrivez `fn make_loud(s: &mut String)`, qui met le texte en majuscules sur place. (Utilisez
> `*s = s.to_uppercase();`. Le `*` signifie « la valeur vers laquelle `s` pointe ».)

## Testez-vous

> **Testez-vous.**
>
> 1.  Quelle est la différence entre `&` et `&mut` ?
> 2.  Énoncez la règle de l’emprunt en une phrase.
> 3.  Pourquoi `let first = &v[0]; v.push(4); println!("{first}");` est-il une erreur ?
> 4.  Quel est le type de `"hello"` ?
> 5.  Pourquoi `fn count(text: &str)` vaut-il mieux que `fn count(text: &String)` ?
> 6.  *[Chapitre 4](04-ownership.md) :* Après `let b = a;`, avec `a` une `String`, pourquoi ne
>     pouvez-vous pas afficher `a` ?
> 7.  *[Chapitre 3](03-functions-and-control-flow.md) :* Que renvoie une fonction dont la dernière
>     ligne est `x + 1;` ?
>
> [Les réponses se trouvent à la fin du livre.](answers.md#answers-05-borrowing)

> **En résumé.**
>
> - `&x` emprunte sans posséder. `&mut x` emprunte avec la permission de modifier.
> - Plusieurs lecteurs, ou un seul rédacteur, jamais les deux. Un emprunt dure jusqu’à sa dernière
>   utilisation.
> - Une référence ne peut jamais survivre à la valeur vers laquelle elle pointe.
> - Une tranche (`&str`, `&[T]`) est une fenêtre empruntée sur une séquence.
> - **L’image à retenir :** chaque variable a des permissions (lire, écrire, posséder), et les
>   emprunts en retirent certaines jusqu’à ce qu’ils soient terminés.
