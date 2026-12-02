<!-- i18n: source=8bdb175a status=draft -->

# Et ensuite ?

<div class="lede">

Vous avez le cœur de Rust. Cette page liste ce que nous avons laissé de côté volontairement, dans
l’ordre où la plupart des gens le rencontrent, et où apprendre chaque partie.

</div>

## Ce que ce livre a laissé de côté

| Sujet                                           | De quoi il s’agit                                                                                      | Quand vous en aurez besoin                                            |
|-------------------------------------------------|--------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------------|
| **Les durées de vie, en profondeur**            | Les structures qui contiennent des références, et plus d’un `'a`.                                      | Quand une structure doit emprunter au lieu de posséder.               |
| **Les pointeurs intelligents (smart pointers)** | `Box<T>`, `Rc<T>`, `RefCell<T>` : d’autres façons de posséder des valeurs et de les partager.          | Pour les arbres, les graphes et l’état partagé.                       |
| **Les objets trait (trait objects)**            | `Box<dyn Trait>` : choisir le type à l’exécution.                                                      | Une liste de types différents qui partagent un trait.                 |
| **Les fils d’exécution (threads)**              | `std::thread`, les canaux, `Arc`, `Mutex`.                                                             | Faire plusieurs choses à la fois sur une seule machine.               |
| **L’asynchrone**                                | `async` / `await` et un environnement d’exécution comme Tokio.                                         | Les serveurs réseau et les nombreuses tâches en attente.              |
| **Les macros que vous écrivez**                 | `macro_rules!` et les macros procédurales.                                                             | Supprimer du code répété que les fonctions ne peuvent pas factoriser. |
| **`unsafe`**                                    | Du code où *vous* promettez ce que le compilateur ne peut pas vérifier.                                | Dialoguer avec des bibliothèques C, et le travail rare de bas niveau. |
| **Les bibliothèques d’erreurs**                 | `thiserror`, `anyhow`.                                                                                 | Les programmes plus grands, avec beaucoup de sortes d’erreurs.        |
| **Des crates utiles**                           | `serde` (lire et écrire des données), `clap` (options de ligne de commande), `reqwest` (HTTP), `rand`. | La plupart des vrais projets.                                         |

Aucun de ces sujets n’exige plus que ce que vous savez maintenant pour *commencer*. Ce sont les
sujets habituels pour la suite, et vous pouvez les aborder dans l’ordre où vos projets les
demandent.

## Faire migrer une application existante vers Rust

Si vous avez déjà une application en TypeScript, JavaScript, Python, C, Go, Ruby ou Java et que vous
voulez la faire migrer vers Rust, c’est à cela que sert [Rust Anything](https://rustanything.ai). Il
planifie quelles parties porter en premier, enregistre ce que fait l’original, et vérifie que chaque
partie en Rust donne les mêmes réponses avant que vous ne basculiez dessus. Ce livre enseigne le
langage. Rust Anything vous aide à l’appliquer à une vraie base de code. L’article que nous
mentionnons dans *À lire d’abord* décrit la même idée à une bien plus grande échelle : garder
l’ancien et le nouveau côte à côte, et prouver qu’ils coïncident.

## Livres et cours

- **[The Rust Programming Language](https://doc.rust-lang.org/book/)**, le livre officiel, souvent
  appelé « le livre ». Nous avons lu le texte officiel en écrivant celui-ci, et il traite en
  profondeur les durées de vie, les pointeurs intelligents et les fils d’exécution.
- **[The Rust Book, Brown University edition](https://rust-book.cs.brown.edu/)**. Le même livre,
  avec des quiz interactifs et des schémas supplémentaires sur la possession. La recherche qui le
  sous-tend est décrite dans l’[annexe E](a5-about.md). (Nous n’avons pas pu ouvrir ce site pendant
  l’écriture ; nous le citons donc sans l’avoir lu.)
- **[Rust by Example](https://doc.rust-lang.org/rust-by-example/)**. De courts exemples exécutables
  pour chaque fonctionnalité.
- **[Rustlings](https://github.com/rust-lang/rustlings)**. De petits programmes cassés que vous
  réparez, ce qui est un excellent entraînement à la lecture des erreurs du compilateur.
- **[La documentation de la bibliothèque standard](https://doc.rust-lang.org/std/)**. Apprenez à la
  lire tôt. Chaque type et chaque méthode s’y trouvent, avec des exemples.
- **[docs.rs](https://docs.rs)**. La documentation de chaque crate de crates.io.
- **[The Cargo Book](https://doc.rust-lang.org/cargo/)**. Tout sur `Cargo.toml` et sur les
  commandes.
- **[The Rust Playground](https://play.rust-lang.org)**. Exécutez un extrait dans le navigateur,
  sans rien installer.

## Idées de projets

Construisez quelque chose de petit chaque semaine. Un projet est le meilleur professeur, et chacun
de ceux-ci n’utilise que ce que vous savez déjà :

1.  **Une liste de tâches** qui enregistre les tâches dans un fichier. (Structures, `Vec`, fichiers,
    `Result`.)
2.  **Un convertisseur d’unités** avec plusieurs unités. (Énumérations, `match`, fonctions.)
3.  **Un jeu de devinette** qui choisit un nombre. (Une crate pour les nombres aléatoires, boucles,
    entrée.)
4.  **Un outil de synthèse de journaux** qui compte les lignes d’erreur par type. (`HashMap`,
    itérateurs, fichiers.)
5.  **Une toute petite banque** avec des comptes et des virements. (Structures, `Result`, tests.)

## Pour continuer à apprendre

- **Lisez le Rust des autres.** Choisissez une petite crate sur [docs.rs](https://docs.rs), cliquez
  sur *source*, et lisez.
- **Lancez toujours `cargo clippy`.** Ses suggestions vous enseignent les idiomes.
- **Relisez les [chapitres 4](04-ownership.md) et [5](05-borrowing.md) dans un mois.** Vous serez
  surpris de voir à quel point ils sont plus clairs.
- **Écrivez d’abord les tests** pour les bogues que vous trouvez.
- **Demandez de l’aide avec un petit exemple.** Réduisez votre problème jusqu’à ce que l’erreur du
  compilateur soit tout ce qui reste ([annexe A](a1-reading-errors.md)), puis postez-le avec le
  message complet.

Vous n’avez pas besoin de tout savoir pour écrire du Rust utile. Vous devez savoir lire l’erreur, et
maintenant vous le savez.
