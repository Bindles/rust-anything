<!-- i18n: source=d3597609 status=draft -->

# Bonjour, Cargo

<div class="lede">

Dans ce chapitre, vous installez Rust, vous lancez votre premier programme et vous faites
connaissance avec l’outil que vous utiliserez tous les jours. Vous allez aussi casser le programme
exprès, pour que la première erreur que vous verrez soit une erreur amicale.

</div>

> **Ce que vous allez apprendre.**
>
> - Comment installer Rust et vérifier qu’il fonctionne.
> - Ce que font `fn main` et `println!`.
> - Comment `cargo new`, `cargo run` et `cargo check` s’articulent.
> - Comment lire les premières lignes d’une erreur du compilateur.

## Installer Rust

Rust s’installe avec un petit outil appelé `rustup`. Il installe le compilateur (`rustc`) et l’outil
de compilation (`cargo`), et il les maintient à jour.

Sous macOS, sous Linux, ou sous Windows avec WSL, lancez ceci dans un terminal :

**Terminal**

``` bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Sous Windows sans WSL, téléchargez `rustup-init.exe` depuis
[rust-lang.org/tools/install](https://www.rust-lang.org/tools/install) et lancez-le. Il peut vous
demander d’installer d’abord les outils de compilation C++ de Visual Studio. Suivez ses
instructions.

Fermez le terminal et ouvrez-en un nouveau. Puis vérifiez les deux outils :

**Terminal**

``` bash
rustc --version
cargo --version
```

**Sortie**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
cargo 1.97.0 (c980f4866 2026-06-30)
```

Si vous voyez deux lignes de version, tout est en place. Si vous voyez « command not found »
(« commande introuvable »), le nouveau terminal n’a pas pris en compte l’installation. Fermez-le et
ouvrez-en un autre.

Il vous faut aussi un éditeur de texte. [Visual Studio Code](https://code.visualstudio.com/) avec
l’extension *rust-analyzer* est un bon choix gratuit. Il souligne les erreurs pendant que vous
tapez. N’importe quel éditeur convient pour ce livre.

## Votre premier programme

> **Prédisez d'abord.**
>
> Lisez ce programme. Ne le lancez pas encore. Qu’attendez-vous comme affichage ? Combien de lignes
> de sortie ?

**main.rs**

``` rust
fn main() {
    println!("Hello, Rust!");
    println!("This is my first program.");
}
```

Enregistrez-le dans un fichier nommé `main.rs`. Puis compilez-le et lancez-le :

**Terminal**

``` bash
rustc main.rs
./main
```

Sous Windows, lancez `main.exe` au lieu de `./main`.

**Sortie**

``` text
Hello, Rust!
This is my first program.
```

Deux lignes, une pour chaque `println!`. Si vous l’aviez deviné, vous lisez déjà Rust correctement.
Voici ce que fait chaque partie.

**`fn main() { ... }`** définit une *fonction* nommée `main`. Une fonction est un bloc de code qui
porte un nom. Tout programme Rust commence à s’exécuter dans `main`. Les accolades `{ }` marquent le
début et la fin du corps de la fonction.

**`println!("...")`** affiche du texte, puis passe à la ligne. Le `!` est important. Il signifie que
`println!` est une *macro*, et non une fonction ordinaire. Pour l’instant, imaginez une macro comme
une fonction qui a le droit de faire des choses spéciales. Celle-ci accepte un texte contenant des
trous `{}`, que vous utiliserez bientôt.

**`;`** termine une instruction. Presque chaque ligne à l’intérieur d’une fonction se termine par un
point-virgule.

**L’indentation** est de quatre espaces. Rust n’en a pas besoin, mais tout le monde l’utilise, et
l’outil `rustfmt` la fait pour vous.

## Cargo fait le reste

Lancer `rustc` à la main fonctionne pour un seul fichier. Les vrais programmes ont de nombreux
fichiers et utilisent les bibliothèques des autres. Pour cela, vous utilisez `cargo`. C’est l’outil
de compilation de Rust, son gestionnaire de paquets et son lanceur de tests réunis en un seul
programme (Figure 4).

<figure>
<img src="figures/compile-flow.svg"
alt="Figure 4. Du fichier source au programme en marche. rustc vérifie votre code avant de produire quoi que ce soit. Si les vérifications réussissent, vous obtenez un programme. Si elles échouent, vous obtenez des messages, et pas de programme." />
<figcaption aria-hidden="true"><strong>Figure 4.</strong> Du fichier source au programme en marche.
rustc vérifie votre code avant de produire quoi que ce soit. Si les vérifications réussissent, vous
obtenez un programme. Si elles échouent, vous obtenez des messages, et pas de
programme.</figcaption>
</figure>

Créez un nouveau projet :

**Terminal**

``` bash
cargo new hello
cd hello
```

**Sortie**

``` text
    Creating binary (application) `hello` package
```

Cargo a créé un dossier de cette forme :

``` text
hello/
├── Cargo.toml     le nom, la version et les bibliothèques du projet
└── src/
    └── main.rs    votre code, qui affiche déjà "Hello, world!"
```

Lancez-le maintenant :

**Terminal**

``` bash
cargo run
```

**Sortie**

``` text
   Compiling hello v0.1.0 (/home/you/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.32s
     Running `target/debug/hello`
Hello, world!
```

Cargo a compilé le code, a placé le programme dans un dossier appelé `target`, puis l’a lancé. Le
chemin après `Compiling` sera celui de votre propre dossier. Vous utiliserez trois commandes en
permanence :

| Commande                | Ce qu’elle fait                                                                              | Quand l’utiliser                                               |
|-------------------------|----------------------------------------------------------------------------------------------|----------------------------------------------------------------|
| `cargo run`             | Compile, puis lance.                                                                         | Pour voir votre programme fonctionner.                         |
| `cargo check`           | Vérifie le code sans produire de programme.                                                  | Pendant que vous écrivez. C’est beaucoup plus rapide.          |
| `cargo build --release` | Produit dans `target/release` un programme plus lent à compiler mais plus rapide à exécuter. | Quand vous voulez partager un programme ou mesurer sa vitesse. |

> **Astuce.**
>
> Prenez l’habitude de lancer `cargo check` toutes les quelques lignes. Le compilateur vous répond
> en un instant, pendant que la modification est encore fraîche dans votre esprit.

> **Vous venez d'un autre langage ?.**
>
> - **Python et JavaScript :** Rust est compilé *à l’avance*. Vous compilez d’abord, puis vous
>   lancez le résultat. Il n’y a pas de boucle lecture-évaluation, mais `cargo check` vous donne une
>   réponse rapide du même genre.
> - **Java et C# :** il n’y a pas de machine virtuelle. Votre programme est du code machine natif.
> - **C et C++ :** `cargo` remplace à la fois `make`, `cmake` et un gestionnaire de paquets. Rust
>   n’a pas de fichiers d’en-tête (header).

## Votre première erreur

Le compilateur de Rust est strict. Au début, c’est agaçant. Au bout d’une semaine, c’est comme avoir
un ami attentif qui lit par-dessus votre épaule. Faisons connaissance.

> **Prédisez d'abord.**
>
> Voici un programme qui contient une erreur. Où se trouve l’erreur, à votre avis ? Que va dire le
> compilateur, selon vous ?

**src/main.rs**

``` rust
fn main() {
    println!("one")
    println!("two");
}
```

Lancez `cargo run` ou `cargo check`. Vous obtenez ceci :

**Ce que dit le compilateur**

``` text
error: expected `;`, found `println`
 --> src/main.rs:2:20
  |
2 |     println!("one")
  |                    ^ help: add `;` here
3 |     println!("two");
  |     ------- unexpected token
```

Lisez une erreur de haut en bas. Toute erreur Rust a les mêmes quatre parties :

1.  **Un titre.** `error: expected ';', found 'println'`. Il dit ce qui s’est mal passé.
2.  **Un endroit.** `--> src/main.rs:2:20` signifie fichier `src/main.rs`, ligne 2, colonne 20.
3.  **Le code, avec des marques dessous.** Le `^` désigne l’endroit exact. Ici, il se trouve juste
    après `println!("one")`, là où un point-virgule devrait être.
4.  **Une suggestion.** `help: add ';' here`. Le compilateur vous indique souvent la correction.

Corrigez en ajoutant le point-virgule. C’est fini. La compétence ne consiste pas à éviter les
erreurs. Elle consiste à lire la première ligne, à trouver l’endroit et à regarder ce que disent les
marques. Nous nous y entraînerons dans chaque chapitre.

## Essayez

> **Essayez.**
>
> 1.  Changez le texte du premier `println!` et relancez.
> 2.  Ajoutez une troisième ligne qui affiche votre nom.
> 3.  Supprimez exprès un guillemet fermant `"` et lancez `cargo check`. Lisez l’erreur. Est-elle
>     aussi claire que celle du point-virgule ?
> 4.  Supprimez le `!` après un `println`. Que suggère le compilateur ?

## Créez-le

> **Créez-le.**
>
> Écrivez un programme qui affiche une fiche de trois lignes :
>
> ``` text
> Nom : <votre nom>
> J'apprends : Rust
> Parce que : <une raison>
> ```
>
> Commencez par `cargo new card`. Il vous suffit de `println!`. Si le programme ne compile pas,
> lisez la première ligne de l’erreur et regardez le numéro de ligne.

## Testez-vous

> **Testez-vous.**
>
> 1.  Quelle est la différence entre `rustc` et `cargo` ?
> 2.  Quelle commande vérifie rapidement votre code sans produire de programme ?
> 3.  Que vous dit le `!` dans `println!` ?
> 4.  Une erreur du compilateur se termine par `--> src/main.rs:7:5`. Que signifient `7` et `5` ?
> 5.  Pourquoi Rust refuse-t-il de compiler un programme qui contient une erreur, même petite ?
>
> [Les réponses se trouvent à la fin du livre.](answers.md#answers-01-hello-cargo)

> **En résumé.**
>
> - `rustup` installe Rust. `cargo new` crée un projet. `cargo run` le lance.
> - Tout programme commence à `fn main`. `println!` affiche une ligne.
> - `cargo check` est le moyen rapide de demander au compilateur ce qu’il en pense.
> - Une erreur du compilateur a un titre, un endroit, du code marqué et souvent une correction.
>   Lisez-la de haut en bas.
