<!-- i18n: source=ab0214e4 status=draft -->

# Projet : un compteur de mots

<div class="lede">

Vous en savez maintenant assez sur Rust pour construire un vrai outil. Dans ce chapitre, nous
écrivons `wordfreq` : un programme en ligne de commande qui lit un fichier texte et affiche ses mots
les plus fréquents. Nous le construisons par petites étapes, nous le testons, et nous utilisons
presque toutes les idées du livre.

</div>

> **Ce que vous allez apprendre.**
>
> - Comment planifier un programme en petits morceaux testables.
> - Comment combiner `HashMap`, `Vec`, fermetures, `Result` et `?` dans un seul programme.
> - Comment lire les arguments de la ligne de commande, des fichiers et l’entrée standard.
> - Comment tester la logique séparément des entrées et des sorties.

## Ce que nous construisons

**Terminal**

``` bash
wordfreq story.txt 3
```

**Sortie**

``` text
   8  the
   4  fox
   3  was
```

Le premier argument est un fichier, et le second est le nombre de mots à afficher. Si vous ne donnez
pas de fichier, le programme lit l’entrée standard (standard input), donc il fonctionne aussi dans
un tube (pipeline). Si vous ne donnez pas de nombre, il en affiche cinq.

Avant d’écrire du code, découpez le travail en morceaux. C’est l’habitude la plus importante en
programmation :

1.  **Compter les mots** d’un texte. Cela n’a besoin d’aucun fichier, donc c’est facile à tester.
2.  **Choisir les plus fréquents** parmi les comptes.
3.  **Obtenir le texte** depuis un fichier ou depuis l’entrée standard.
4.  **Afficher** le résultat, et signaler les erreurs.

Les deux premiers morceaux sont de la logique pure : du texte en entrée, des données en sortie. Les
autres touchent au monde extérieur. Nous les gardons séparés, pour pouvoir tester la logique sans
aucun fichier.

## Étape 1 : compter les mots

Démarrez un projet :

**Terminal**

``` bash
cargo new wordfreq
cd wordfreq
```

Ouvrez `src/main.rs`. Il nous faut une fonction qui prend un texte et renvoie une table associant
chaque mot à son nombre d’occurrences. Qu’est-ce qui doit compter comme un mot ? Restons simples :
découper sur les espaces, retirer la ponctuation aux deux extrémités, et ignorer la casse. Ainsi
`The`, `the,` et `THE!` sont tous `the`.

> **Prédisez d'abord.**
>
> Avant de lire le code, réfléchissez : quelle collection du [chapitre 8](08-collections.md)
> convient pour « compter combien de fois chaque chose apparaît » ? Quelle méthode de cette
> collection avons-nous utilisée pour le même travail ?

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

**Sortie**

``` text
[("cat", 1), ("end", 1), ("hat", 1), ("the", 3)]
```

Lisez le corps de la boucle comme une histoire :

- `raw` est un morceau de texte comme `"HAT."`. C’est une tranche de chaîne (`&str`) empruntée à
  `text`, donc rien n’est encore copié.
- `trim_matches(...)` retire des caractères aux deux extrémités. La fermeture
  `|c: char| !c.is_alphanumeric()` est vraie pour tout caractère qui n’est ni une lettre ni un
  chiffre, comme la ponctuation ([chapitre 11](11-closures-and-iterators.md)).
- `.to_lowercase()` crée une nouvelle `String`, qui possède ses données. Nous avons besoin de la
  posséder, parce que la table va la stocker.
- `if word.is_empty() { continue; }` saute un « mot » qui n’était que de la ponctuation, comme
  `...`.
- `*counts.entry(word).or_insert(0) += 1;` est la ligne de comptage du
  [chapitre 8](08-collections.md). Ici, `word` est **déplacé** dans la table. Après cette ligne, il
  n’est plus à nous ([chapitre 4](04-ownership.md)).

Remarquez que la fonction prend `&str`, et non `String`. Elle ne fait que lire le texte, donc elle
emprunte ([chapitre 5](05-borrowing.md)). Les appelants peuvent passer un littéral, une `String`
empruntée avec `&`, ou une partie de l’une d’elles.

## Étape 2 : choisir les premiers

Une `HashMap` n’a pas d’ordre, donc nous la transformons en `Vec` de paires et nous trions celui-ci.
Nous voulons le plus grand nombre d’abord, et, à nombre égal, les mots dans l’ordre alphabétique,
pour que la sortie soit toujours la même.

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

**Sortie**

``` text
   3  b
   2  a
```

La nouvelle fonction est `top_n`. Regardons ses parties.

- `counts: HashMap<...>` prend la table **par valeur**. Cette fonction est la dernière à utiliser la
  table, donc elle en prend la possession, et `into_iter()` en sort les paires par déplacement, sans
  les copier.
- `.sort_by(|a, b| ...)` trie avec une fermeture. `b.1.cmp(&a.1)` compare les nombres en mettant `b`
  en premier, ce qui inverse l’ordre, donc le plus grand nombre vient en premier. `.then(...)` n’est
  utilisé que lorsque les nombres sont égaux, et il compare alors les mots, `a` avant `b`.
- `truncate(n)` réduit la liste à `n` éléments au plus. S’il y en a moins, il ne fait rien.

Les paires sont des tuples `(String, usize)`. Le `.0` est le mot et le `.1` est le nombre
([chapitre 2](02-values-and-variables.md)).

## Étape 3 : tester la logique

Les deux fonctions sont pures, ce qui rend les tests faciles. Nous ajoutons un module de tests en
bas du fichier ([chapitre 12](12-modules-crates-tests.md)). Chaque test appelle une fonction avec
une petite entrée et vérifie la réponse.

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

**Terminal**

``` bash
cargo test
```

**Sortie**

``` text
running 3 tests
test tests::counts_words_ignoring_case_and_punctuation ... ok
test tests::empty_text_has_no_words ... ok
test tests::top_n_sorts_by_count_then_name ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Tout est vert. Le test du milieu est le plus intéressant : il vérifie un cas facile à oublier, une
entrée faite uniquement de ponctuation. Quand vous trouverez un bogue plus tard, ajoutez d’abord un
test comme celui-ci.

## Étape 4 : fichiers, arguments et erreurs

Passons au monde extérieur. Nous devons lire les arguments de la ligne de commande, obtenir le texte
depuis un fichier ou depuis l’entrée standard, et signaler poliment les problèmes. Chacune de ces
opérations peut échouer, donc nous renvoyons un `Result` depuis `main` et nous utilisons `?`
([chapitre 9](09-errors.md)).

Remplacez `main` par celle-ci :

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

Lisez-la lentement. Elle utilise beaucoup de choses que vous connaissez.

- `env::args()` donne un itérateur sur les mots de la ligne de commande. Le premier est le nom du
  programme lui-même, donc `.skip(1)` l’écarte. `args.next()` prend le suivant sous la forme d’une
  valeur `Option<String>` : `Some` si l’utilisateur l’a saisi, `None` sinon.
- `match args.next() { Some(text) => text.parse()?, None => 5 }` lit le nombre facultatif. Si
  l’utilisateur a saisi autre chose qu’un nombre, `?` renvoie l’erreur depuis `main`. S’il n’a rien
  saisi, la valeur par défaut est 5.
- `match path { ... }` choisit d’où vient le texte. `fs::read_to_string(path)?` lit un fichier
  entier dans une `String`, et `?` s’occupe d’un fichier manquant. Sans fichier,
  `io::read_to_string(io::stdin())?` lit tout ce qui arrive par le tube.
- La boucle `for` affiche chaque paire. `{count:>4}` aligne le nombre à droite sur quatre colonnes.
- `Ok(())` dit : tout a fonctionné, et il n’y a rien à renvoyer.

Ajoutez les lignes `use` en haut, et voici le programme complet :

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

Les commentaires `///` sont des *commentaires de documentation* : ils décrivent l’élément situé en
dessous, et des outils peuvent les transformer en documentation.

## Étape 5 : essayez-le

Créez un petit fichier texte appelé `story.txt` dans le dossier du projet :

``` text
The fox jumped over the fence. The dog, the cat and the fox were friends.
Was the fox quick? The fox was very quick, and the dog was not.
```

Lancez-le maintenant avec un nombre, sans nombre, et à travers un tube :

**Terminal**

``` bash
cargo run -- story.txt 3
```

**Sortie**

``` text
   8  the
   4  fox
   3  was
```

(Le `--` dit à `cargo` que ce qui suit appartient à *votre* programme et non à `cargo`.)

**Terminal**

``` bash
cargo run -- story.txt
```

**Sortie**

``` text
   8  the
   4  fox
   3  was
   2  and
   2  dog
```

**Terminal**

``` bash
echo "to be or not to be" | cargo run --
```

**Sortie**

``` text
   2  be
   2  to
   1  not
   1  or
```

À nombre égal, les mots sont triés dans l’ordre alphabétique, donc `be` vient avant `to`, et `not`
avant `or`. C’est le comportement que nous avons testé.

Voyons maintenant à quoi ressemble une erreur, pour un mauvais nombre et pour un fichier manquant :

**Terminal**

``` bash
cargo run -- story.txt abc
cargo run -- missing.txt
```

**Sortie**

``` text
Error: ParseIntError { kind: InvalidDigit }
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Les deux échouent proprement, avec un message et un code de sortie différent de zéro, et rien ne
panique. Les messages ne sont pas très aimables, et c’est une bonne première amélioration à faire
vous-même (voir *Créez-le* plus bas).

## Dernières touches

Deux outils donnent à votre code le même aspect que celui de tout le monde. Lancez-les avant de
partager un projet :

**Terminal**

``` bash
cargo fmt
cargo clippy
```

`cargo fmt` met en forme votre code de la manière standard. `cargo clippy` est un analyseur statique
(linter) : il lit votre code et suggère des améliorations, souvent avec une explication. Le
programme de ce chapitre réussit les deux sans un seul message.

Quand vous voulez un programme plus rapide à partager avec d’autres, compilez-le en mode release :

**Terminal**

``` bash
cargo build --release
```

Le résultat se trouve dans `target/release/wordfreq`. Vous pouvez copier ce seul fichier sur un
autre ordinateur du même type (même système d’exploitation et même processeur), sans que Rust y soit
installé.

## Un regard en arrière sur ce que vous avez utilisé

Ce petit programme a utilisé une grande partie du livre :

| Idée                               | Où elle est apparue                                 | Chapitre |
|------------------------------------|-----------------------------------------------------|----------|
| Fonctions, `if`, `for`, `continue` | `count_words`                                       | 3        |
| Emprunt avec `&str`                | le paramètre `text`                                 | 5        |
| Possession et déplacements         | `word` déplacé dans la table, `counts` dans `top_n` | 4        |
| Tuples                             | `(String, usize)`                                   | 2        |
| `HashMap`, `Vec`, `String`         | les données                                         | 8        |
| `Option` et `match`                | les arguments                                       | 7        |
| `Result`, `?`, `Box<dyn Error>`    | `main`                                              | 9        |
| Fermetures, tri                    | `trim_matches`, `sort_by`                           | 11       |
| `mod tests`, `assert_eq!`          | les tests                                           | 12       |

## Créez-le

> **Créez-le.**
>
> Choisissez-en un ou plusieurs, et faites-les un par un, en lançant les tests après chacun.
>
> 1.  **Une erreur plus aimable.** Si le fichier ne peut pas être ouvert, affichez
>     `could not read 'missing.txt'` au lieu de l’erreur brute. (Indice : utilisez `match` sur
>     `fs::read_to_string(&path)`, puis `std::process::exit(1)` après avoir écrit sur l’erreur
>     standard avec `eprintln!`.)
> 2.  **Une longueur minimale.** Ajoutez un troisième argument, la longueur minimale d’un mot, et
>     ignorez les mots plus courts. Écrivez d’abord un test.
> 3.  **Afficher un pourcentage.** Pour chaque mot, affichez aussi quel pourcentage de tous les mots
>     il représente. Il vous faut le total.
> 4.  **Mots les plus longs.** Ajoutez une fonction `longest_words(counts, n)` et un test pour elle.
> 5.  **Une structure.** Remplacez les tuples par `struct WordCount { word: String, count: usize }`,
>     avec `#[derive(Debug, PartialEq)]`. Mettez les tests à jour.

## Testez-vous

> **Testez-vous.**
>
> 1.  Pourquoi `count_words` est-elle une bonne fonction à tester, comparée à `main` ?
> 2.  Pourquoi `count_words` prend-elle `&str` et non `String` ?
> 3.  Que fait `.then(...)` dans la fermeture de `sort_by` ?
> 4.  Que signifie `Ok(())` à la fin de `main` ?
> 5.  Que se passerait-il si l’utilisateur donnait un fichier qui n’existe pas ? Quelle ligne en
>     décide ?
> 6.  *[Chapitre 5](05-borrowing.md) :* Que signifie, pour une fonction, emprunter une valeur ?
> 7.  *[Chapitre 4](04-ownership.md) :* Après `*counts.entry(word).or_insert(0) += 1;`, pouvez-vous
>     encore utiliser `word` ? Pourquoi, ou pourquoi pas ?
>
> [Les réponses se trouvent à la fin du livre.](answers.md#answers-13-project-wordfreq)

> **En résumé.**
>
> - Découpez un programme en logique pure (facile à tester) et en entrées/sorties (gardées minces).
> - Planifiez par petites étapes, et lancez le code après chacune.
> - `main` peut renvoyer `Result<(), Box<dyn Error>>` pour que `?` fonctionne avec les fichiers et
>   les nombres.
> - Les tests protègent la logique. `cargo fmt` et `cargo clippy` gardent le code propre.
> - Vous connaissez maintenant le cœur de Rust. Les annexes vous donnent un guide de terrain, un
>   aide-mémoire, un glossaire et la suite à explorer.
