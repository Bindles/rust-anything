<!-- i18n: source=5b41a157 status=draft -->

# La possession

<div class="lede">

C’est l’idée qui distingue Rust de tous les langages que vous connaissez peut-être. Elle demande un
peu de temps pour se laisser voir. Lisez ce chapitre lentement, exécutez chaque exemple, et
attendez-vous à le lire deux fois. C’est normal, et ce n’est pas le signe que vous vous y prenez
mal.

</div>

> **Ce que vous allez apprendre.**
>
> - Où vivent les valeurs en mémoire : la pile et le tas.
> - Les trois règles de la possession.
> - Ce qu’est un *déplacement*, et pourquoi le compilateur vous empêche d’utiliser une valeur
>   déplacée.
> - La différence entre déplacer, copier et cloner.
> - Ce qui se passe quand vous passez une valeur à une fonction.

## Le problème que résout la possession

Tout programme a besoin de mémoire pour ses données. Une partie de cette mémoire est prise pendant
que le programme s’exécute, par exemple quand vous lisez un fichier ou construisez une liste à
partir de ce que saisit l’utilisateur. Quelqu’un doit rendre cette mémoire quand elle n’est plus
nécessaire. Il existe trois façons courantes de le faire.

- **Un ramasse-miettes** (garbage collector) : Java, Go, JavaScript et, sous une forme apparentée,
  Python. Une partie de l’environnement d’exécution du langage repère les données inutilisées et les
  libère. C’est facile pour vous, et cela coûte du temps et de la mémoire pendant que le programme
  s’exécute.
- **À la main** : C, C++. Vous libérez la mémoire vous-même. C’est rapide, et facile à rater : si
  vous libérez trop tôt, vous utilisez des données mortes ; si vous libérez deux fois, vous
  corrompez la mémoire ; si vous oubliez, la mémoire fuit.
- **La possession** (ownership) : Rust. Un petit ensemble de règles, vérifiées par le compilateur,
  décide quand chaque morceau de mémoire est libéré. Il n’y a ni ramasse-miettes ni `free` manuel.
  Si votre code enfreint une règle, il ne compile pas.

Le prix de la méthode de Rust : vous devez apprendre les règles. Le reste de ce chapitre présente
ces règles.

## Deux endroits pour les données : la pile et le tas

L’ordinateur range vos données à deux endroits. Il vous suffit d’une image approximative de chacun.

La **pile** (stack) est rapide et bien ordonnée. Pensez à une pile d’assiettes. Vous ne pouvez poser
une assiette qu’au sommet, et n’en retirer qu’une du sommet. Chaque variable dont la taille est
connue à l’avance, comme un `i32`, vit ici. Quand une fonction se termine, ses assiettes sont
retirées.

Le **tas** (heap) est un grand espace ouvert. Quand vous avez besoin de place pour quelque chose
dont la taille n’est pas connue à l’avance, comme un texte saisi par un utilisateur, vous demandez
un morceau du tas et vous recevez son adresse. Cette adresse est petite et de taille fixe, elle peut
donc se trouver sur la pile. Les données vers lesquelles elle pointe restent sur le tas jusqu’à ce
que quelqu’un les libère.

Une valeur `String` utilise les deux (Figure 6). Sur la pile, elle garde trois petits champs : un
pointeur vers les caractères, le nombre de caractères qu’elle contient en ce moment (la *longueur*,
length), et la place qu’elle a réservée (la *capacité*, capacity). Les caractères eux-mêmes sont sur
le tas.

<figure>
<img src="figures/stack-heap.svg"
alt="Figure 6. Une valeur String vit à deux endroits. La petite partie de taille fixe est sur la pile et pointe vers le texte sur le tas." />
<figcaption aria-hidden="true"><strong>Figure 6.</strong> Une valeur String vit à deux endroits. La
petite partie de taille fixe est sur la pile et pointe vers le texte sur le tas.</figcaption>
</figure>

C’est l’image à garder en tête pour le reste du chapitre. La possession concerne surtout la partie
qui est sur le tas : *qui est responsable de la libérer ?*

## Les trois règles

> **L'image à retenir.**
>
> 1.  Chaque valeur a un **propriétaire** (owner) : pour l’instant, une variable.
> 2.  Il ne peut y avoir qu’**un seul propriétaire à la fois**.
> 3.  Quand le propriétaire **sort de la portée** (scope), la valeur est **détruite** (dropped) : sa
>     mémoire est libérée.

La *portée* est la partie du code où une variable existe. Elle commence au `let` et se termine à
l’accolade fermante `}` du bloc dans lequel elle se trouve.

Vous pouvez voir ces règles à l’œuvre. Ce programme définit un petit type qui affiche un message
quand il est détruit. N’étudiez pas encore la façon dont ce type est écrit. Lisez simplement la
sortie.

> **Prédisez d'abord.**
>
> Trois valeurs sont créées : `a`, `b` et `c`. Dans quel ordre pensez-vous que les lignes « drop »
> apparaissent ?

**src/main.rs**

``` rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    {
        let _b = Noisy("b");
        println!("inner block ends");
    }
    let _c = Noisy("c");
    println!("main ends");
}
```

**Sortie**

``` text
inner block ends
drop b
main ends
drop c
drop a
```

La valeur `b` est détruite dès que son bloc se termine. À la fin de `main`, les valeurs sont
détruites dans l’ordre **inverse** de leur création : `c` d’abord, puis `a`. Vous n’avez écrit
aucune ligne pour libérer quoi que ce soit. Rust a inséré l’appel pour vous, à l’accolade fermante.

## Déplacer une valeur

Voici maintenant ce qui surprend. Un programme avec des nombres :

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");
}
```

**Sortie**

``` text
x = 5, y = 5
```

Les deux sont utilisables. Voyons maintenant la même forme, avec une valeur `String`.

> **Prédisez d'abord.**
>
> Ce programme compile-t-il ? Il n’y a que deux réponses possibles, et vous connaissez déjà les
> trois règles.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;

    println!("{s1}, world!");
}
```

**Ce que dit le compilateur**

``` text
error[E0382]: borrow of moved value: `s1`
 --> src/main.rs:5:16
  |
2 |     let s1 = String::from("hello");
  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
3 |     let s2 = s1;
  |              -- value moved here
4 |
5 |     println!("{s1}, world!");
  |                ^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let s2 = s1.clone();
  |                ++++++++
```

Il ne compile pas. Lisez l’erreur comme une histoire (Figure 7) : la variable `s1` naît à la ligne
2, est *déplacée* (moved) à la ligne 3, puis est utilisée à la ligne 5, alors qu’elle a disparu.

<figure>
<img src="figures/error-anatomy.svg"
alt="Figure 7. Les parties d’une erreur du compilateur, à partir de l’erreur ci-dessus. Les lignes longues sont raccourcies. Lisez les numéros dans l’ordre : quoi, où, comment tout a commencé, où la valeur a été déplacée, quelle ligne enfreint la règle, et une correction suggérée." />
<figcaption aria-hidden="true"><strong>Figure 7.</strong> Les parties d’une erreur du compilateur, à
partir de l’erreur ci-dessus. Les lignes longues sont raccourcies. Lisez les numéros dans l’ordre :
quoi, où, comment tout a commencé, où la valeur a été déplacée, quelle ligne enfreint la règle, et
une correction suggérée.</figcaption>
</figure>

Pourquoi `s1` a-t-elle disparu ? Regardez ce que fait `let s2 = s1;` à la mémoire (Figure 8). Rust
copie les trois petits champs sur la pile : pointeur, longueur, capacité. Il ne copie **pas** le
texte sur le tas, car cela pourrait être lent si le texte est grand. Maintenant, `s1` et `s2`
pointent toutes les deux vers les mêmes données du tas. Si les deux avaient le droit de vivre, les
deux essaieraient de les libérer à la fin, et la mémoire serait libérée deux fois, ce qui est un
bogue grave.

Les règles 1 et 2 l’empêchent. Il ne peut y avoir qu’un seul propriétaire ; après la ligne
`let s2 = s1;`, le propriétaire est donc `s2`, et `s1` n’est plus valide. Nous disons que la valeur
a été **déplacée** de `s1` vers `s2`.

<figure>
<img src="figures/move.svg"
alt="Figure 8. Ce que fait let s2 = s1. Seule la petite partie de la pile est copiée. L’ancienne variable est barrée, donc un seul propriétaire libérera le texte du tas." />
<figcaption aria-hidden="true"><strong>Figure 8.</strong> Ce que fait let s2 = s1. Seule la petite
partie de la pile est copiée. L’ancienne variable est barrée, donc un seul propriétaire libérera le
texte du tas.</figcaption>
</figure>

Un déplacement change qui est responsable du nettoyage. Le texte du tas n’est pas copié et rien
n’est libéré. Seule la petite partie de la pile est copiée (Figure 9).

<figure>
<img src="figures/ownership-timeline.svg"
alt="Figure 9. Qui possède le texte, ligne par ligne. La possession passe de s1 à s2 à la deuxième ligne de l’exemple, et l’accolade fermante de s2 libère la mémoire." />
<figcaption aria-hidden="true"><strong>Figure 9.</strong> Qui possède le texte, ligne par ligne. La
possession passe de s1 à s2 à la deuxième ligne de l’exemple, et l’accolade fermante de s2 libère la
mémoire.</figcaption>
</figure>

> **Vous venez d'un autre langage ?.**
>
> - **Python et JavaScript :** `s2 = s1` crée deux noms pour le même objet, et les deux noms restent
>   valides. Rust ne l’autorise pas pour les données possédées, car il ne saurait pas qui libère la
>   mémoire.
> - **C++ :** en C++, `s2 = s1` fait une copie. Le `let s2 = s1;` de Rust se comporte comme
>   `s2 = std::move(s1)`, sauf qu’aucun constructeur de déplacement ne s’exécute et que le
>   compilateur **interdit** d’utiliser `s1` ensuite.
> - **Java et Go :** vous n’y pensez jamais, car un ramasse-miettes s’en charge. Rust demande un peu
>   de réflexion au départ, et en échange il n’y a pas de ramasse-miettes à l’exécution.

## Copy : quand un déplacement n’est pas un déplacement

Pourquoi l’exemple avec `i32` a-t-il fonctionné ? Parce qu’un entier se trouve entièrement sur la
pile. Il n’a pas de données sur le tas, donc il n’y a rien à libérer et rien à confondre. Un type de
ce genre est marqué `Copy` : l’assigner fait une vraie copie indépendante, et les deux variables
restent valides.

Parmi les types que vous avez rencontrés, ceux-ci sont `Copy` : tous les entiers, les nombres à
virgule flottante, `bool`, `char`, les références `&`, et les tuples et tableaux composés uniquement
de types `Copy`. Le type `String` ne l’est pas, car il possède des données sur le tas.

## Clone : une copie sur demande

Si vous voulez vraiment deux valeurs `String` distinctes, dites-le avec `.clone()`. Cet appel copie
aussi les données du tas.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {s1}, s2 = {s2}");
}
```

**Sortie**

``` text
s1 = hello, s2 = hello
```

Il y a maintenant deux propriétaires de deux morceaux distincts de données du tas. L’appel
`.clone()` dans le code est un petit signal : *cela peut coûter cher.* Rust ne copie jamais les
données du tas dans votre dos, et l’appel `.clone()` vous signale que cela se produit.

> **Attention.**
>
> Ne corrigez pas chaque erreur de possession en ajoutant `.clone()`. Cela marche, mais cela cache
> la vraie question : *cette partie du code doit-elle posséder les données, ou seulement les
> regarder ?* Le chapitre suivant vous donne une meilleure réponse.

## La possession et les fonctions

Passer une valeur à une fonction fonctionne exactement comme `let`. La valeur est déplacée.

> **Prédisez d'abord.**
>
> `takes` reçoit une valeur `String`. Après l’appel, `main` affiche `name`. Cela va-t-il
> fonctionner ?

**src/main.rs**

``` rust
fn takes(s: String) {
    println!("{s}");
}

fn main() {
    let name = String::from("Ada");
    takes(name);
    println!("{name}");
}
```

**Ce que dit le compilateur**

``` text
error[E0382]: borrow of moved value: `name`
 --> src/main.rs:8:16
  |
6 |     let name = String::from("Ada");
  |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
7 |     takes(name);
  |           ---- value moved here
8 |     println!("{name}");
  |                ^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `takes` to borrow instead if owning the value isn't necessary
```

`takes(name)` a donné la valeur `String` à la fonction. Le paramètre `s` de la fonction en est
devenu le propriétaire, et quand `takes` s’est terminée, `s` est sortie de la portée et le texte a
été détruit. À la ligne 8, il ne reste plus rien à afficher.

Regardez la `note` du compilateur : *consider changing this parameter type to borrow instead*
(« envisagez plutôt de changer le type de ce paramètre pour emprunter »). C’est l’idée du chapitre
suivant.

Une façon de s’en sortir est de rendre la valeur, en la renvoyant :

**src/main.rs**

``` rust
fn shout(s: String) -> String {
    let mut s = s;
    s.push('!');
    s
}

fn main() {
    let name = String::from("Ada");
    let name = shout(name);
    println!("{name}");
}
```

**Sortie**

``` text
Ada!
```

Cela fonctionne : `name` est déplacée dans la fonction, et un nouveau propriétaire reçoit la valeur
en retour. Cela paraît aussi maladroit. Si vous voulez demander « quelle est la longueur de ce
texte ? », vous ne voulez pas le remettre puis le récupérer. Pour cela, Rust a les *références*.

## Remettez les lignes dans l’ordre

> **Remettez les lignes dans l'ordre.**
>
> Ce programme crée une valeur `String`, en fait une copie indépendante, ajoute `!` à la copie et
> affiche les deux. Remettez les lignes dans l’ordre.
>
> ``` text
> println!("{a} {b}");
> let mut b = a.clone();
> }
> let a = String::from("hi");
> fn main() {
> b.push('!');
> ```

## Essayez

> **Essayez.**
>
> 1.  Retirez `.clone()` de l’exemple du clone et lisez l’erreur.
> 2.  Dans l’exemple des nombres, faites de `x` et `y` des `String`, et voyez quelle ligne proteste.
> 3.  Dans l’exemple `Noisy`, ajoutez une quatrième valeur `_d` dans un nouveau bloc interne, et
>     prédisez la sortie avant de lancer le programme.
> 4.  Remplacez `takes(name)` par `takes(name.clone())`. Cela compile. Est-ce la bonne correction,
>     ou y en a-t-il une meilleure ? (Gardez votre réponse ; le [chapitre 5](05-borrowing.md) y
>     revient.)

## Testez-vous

> **Testez-vous.**
>
> 1.  Énoncez les trois règles de la possession.
> 2.  Après `let b = a;`, quand pouvez-vous encore utiliser `a`, et quand ne le pouvez-vous pas ?
> 3.  Que fait `.clone()` que ne fait pas un déplacement ?
> 4.  Quand une valeur est-elle détruite ?
> 5.  Qu’arrive-t-il à `name` quand vous appelez `takes(name)`, si `takes` a un paramètre `String` ?
> 6.  *[Chapitre 3](03-functions-and-control-flow.md) :* Quelle est la valeur d’un bloc dont la
>     dernière ligne se termine par un point-virgule ?
>
> [Les réponses se trouvent à la fin du livre.](answers.md#answers-04-ownership)

> **En résumé.**
>
> - Chaque valeur a un propriétaire. Quand le propriétaire quitte la portée, la valeur est détruite.
> - Assigner ou passer une valeur possédée la **déplace**. L’ancienne variable ne peut plus être
>   utilisée.
> - Les types simples, qui ne vivent que sur la pile, comme les nombres, sont `Copy` : ils sont
>   copiés à la place.
> - `.clone()` fait une vraie copie sur demande.
> - **L’image à retenir :** une valeur `String` est une petite chose sur la pile qui pointe vers du
>   texte sur le tas, et exactement une variable la possède.
