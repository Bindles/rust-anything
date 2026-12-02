<!-- i18n: source=3a447e01 status=draft -->

# À propos de ce livre

<div class="lede">

Comment Rust pour tous a été fait, sur quoi il s’appuie, avec quel degré de certitude, et ce que
nous n’avons pas pu vérifier. Nous pensons qu’un livre qui enseigne doit aussi montrer comment il a
été fait.

</div>

## Sur quoi il s’appuie

- **La documentation officielle de Rust.** *The Rust Programming Language* (la copie livrée avec
  Rust 1.97) nous a servi à planifier l’ordre et l’étendue du livre. Nous avons parcouru sa table
  des matières et les titres de chaque chapitre, du 1 au 10, et lu de près les chapitres sur la
  possession et l’emprunt, puisque c’est là que les débutants peinent le plus. Nous n’avons pas lu
  chaque page. Les exemples de ce livre sont les nôtres, et chacun a été exécuté.
- **L’article d’Anthropic [Migrating the Claude API to
  Rust](https://www.anthropic.com/research/migrating-api-to-rust)** (novembre 2026). Nous l’avons
  utilisé de deux façons. Les résultats cités dans *À lire d’abord* en viennent, et les chiffres
  (environ 70 % de CPU en moins par requête, plus de 80 % de mémoire en moins par requête, environ
  20 % de temps médian en moins avant le premier jeton) ont été vérifiés deux fois sur la page. Nous
  avons aussi appris de la façon dont il est écrit : des titres simples, une figure par idée, des
  figures numérotées et mentionnées dans le texte, des légendes qui énoncent ce qu’il faut retenir,
  des remarques honnêtes sur ce qu’une figure ne montre pas, et un ton calme avec de vrais chiffres.
- **La recherche sur la façon dont les débutants apprennent.** Décrite plus bas.

Rust pour tous est un livre de [Rust Anything](https://rustanything.ai), la boîte à outils qui fait
migrer une application vers Rust pièce par pièce et vérifie qu’elle se comporte toujours de la même
façon. Il n’est affilié ni à Anthropic, ni à la Rust Foundation, ni au projet Rust, ni à Brown
University.

## La méthode d’enseignement, et les preuves

Nous avons choisi une méthode avant d’écrire, à partir des recherches ci-dessous. Là où les preuves
sont minces, nous le disons.

| Principe                                                                                      | Ce que nous avons fait                                                                                                                                        | Source principale                                                                                                                              | Solidité                                                                                                                                                                                                                                                                                                                     |
|-----------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| S’exercer à se tester et espacer les révisions valent mieux que relire.                       | *Testez-vous* dans chaque chapitre, avec des questions des chapitres précédents mêlées aux autres. Les réponses sont à la fin du livre, pas sous la question. | Dunlosky, Rawson, Marsh, Nathan et Willingham (2013), *Psychological Science in the Public Interest*                                           | S’exercer à se tester et l’espacement ont été jugés « très utiles » dans cette synthèse. Elle portait surtout sur des faits, pas sur la programmation. Mêler d’anciennes questions aux nouvelles, c’est de l’entrelacement, qui est moins bien soutenu.                                                                      |
| Lire et prédire le code avant de l’écrire.                                                    | Les encadrés *Prédisez d’abord*, puis *Essayez*, puis *Créez-le*.                                                                                             | Sentance, Waite et Kallia (2019), l’approche PRIMM, *Computer Science Education*                                                               | Un cadre bien motivé. Les évaluations en classe ont été positives, mais, pour ce que nous avons vu, ce n’étaient pas des essais contrôlés.                                                                                                                                                                                   |
| Les novices apprennent à partir d’exemples résolus, et l’avantage s’efface avec l’expérience. | Des exemples complets au début, des exercices ouverts plus longs ensuite.                                                                                     | La théorie de la charge cognitive de Sweller (nous n’avons pas revérifié quel article citer) ; Kalyuga (2007), *Educational Psychology Review* | Bien établi pour les novices, et l’avantage s’inverse quand la compétence grandit. Nous n’avons lu que les résumés.                                                                                                                                                                                                          |
| Nommer les étapes d’un exemple aide à résoudre de nouveaux problèmes.                         | Les pas à pas nomment chaque partie du code, dans l’ordre.                                                                                                    | Margulieux, Catrambone et Guzdial (2016), *Computer Science Education*                                                                         | Prometteur pour les débutants en programmation.                                                                                                                                                                                                                                                                              |
| Enseigner le modèle mental, pas seulement la syntaxe.                                         | Des images de la pile et du tas, et les mêmes images de la possession réutilisées dans chaque chapitre.                                                       | Sorva (2013), *ACM Transactions on Computing Education*, sur les « machines notionnelles »                                                     | Une synthèse très citée qui défend cette thèse. Ce n’est pas une expérience. Nous avons lu le résumé.                                                                                                                                                                                                                        |
| La possession demande un modèle, et une vue en termes de permissions aide.                    | Le [chapitre 5](05-borrowing.md) explique l’emprunt comme des permissions qu’un emprunt retire puis rend.                                                     | Crichton, Gray et Krishnamurthi (2023), OOPSLA                                                                                                 | Une seule étude, menée par les auteurs du modèle, qui rapporte de meilleurs scores à un test sur la possession (un effet d’ampleur moyenne) pour les lecteurs du chapitre réécrit. D’après les résumés que nous avons lus, elle comparait les lecteurs de deux versions du livre et n’était pas un essai randomisé.          |
| Beaucoup de lecteurs du livre officiel de Rust s’arrêtent à la possession.                    | Les [chapitres 4](04-ownership.md) et [5](05-borrowing.md) reçoivent le plus de soin, le plus d’images et le plus d’exercices.                                | Crichton et Krishnamurthi (2024), OOPSLA, une étude de plus de 60 000 lecteurs                                                                 | Une grande étude. Zhu et al. (2022), ICSE, a étudié ce que les programmeurs Rust trouvent difficile, mais nous n’avons pas pu lire ses conclusions, donc nous ne nous appuyons pas dessus ici.                                                                                                                               |
| Réordonner du code est un entraînement efficace.                                              | *Remettez les lignes dans l’ordre*, sans ligne en trop.                                                                                                       | Hou, Ericson et Wang (2023), ITiCSE ; Harms, Chen et Kelleher (2016), ICER                                                                     | Les problèmes de Parsons ont donné le même apprentissage plus vite, pas plus d’apprentissage, chez des étudiants de premier cycle. Des lignes « leurres » en plus ont coûté de l’efficacité à de jeunes novices, bien que des travaux plus récents disent le contraire. Nous les avons laissées de côté pour rester simples. |
| Les erreurs du compilateur peuvent enseigner, mais les preuves sont partagées.                | Chaque erreur est réelle, puis expliquée avec l’idée qui la sous-tend, pas seulement avec le message.                                                         | Becker (2016) ; Pettit et Homer (2017)                                                                                                         | Partagées : l’une a trouvé moins d’erreurs, l’autre aucun bénéfice, toutes deux avec des débutants en Java. Nous n’avons trouvé aucune étude à ce sujet pour Rust.                                                                                                                                                           |

### Ce que nous n’avons pas pu vérifier

L’environnement isolé (sandbox) utilisé pour écrire ce livre pouvait lire des résultats de recherche
et certaines pages web, mais pas le texte complet de la plupart des articles, ni l’édition de Brown
du livre de Rust. Donc :

- Nous avons lu des **résumés et des synthèses** pour les articles ci-dessus, et pas chaque article
  en entier. Les chiffres qui en viennent sont de seconde main, et ce livre n’en cite aucun.
- Nous n’avons **pas lu l’édition de Brown** du livre. Ce que nous en disons vient des articles de
  recherche qui la décrivent.
- **Aucune étude n’a testé exactement cette combinaison de méthodes.** Le schéma des chapitres est
  de notre conception, à partir des éléments ci-dessus. S’il fonctionne pour vous, ou non, nous
  aimerions le savoir.
- L’affirmation que Rust est plus difficile à apprendre que certains langages vient d’enquêtes
  auprès d’apprenants. C’est une perception, et elle peut être différente pour vous.

## Comment le code a été vérifié

Chaque programme de ce livre a été compilé avec un vrai compilateur et, quand il se termine
normalement, exécuté, puis sa sortie a été comparée au texte. Le programme même qui construit le
livre fait cette vérification, et il fait échouer la construction si quelque chose diffère. En
détail :

- Les programmes qui doivent compiler et donner la sortie affichée : vérifiés en les exécutant.
- Les programmes qui doivent échouer : vérifiés comme échouant, et chaque ligne de l’erreur montrée
  dans le livre doit apparaître dans le vrai message du compilateur. Nous avons raccourci les longs
  messages sans jamais modifier une ligne.
- Les programmes qui doivent paniquer ou faire échouer un test : vérifiés de la même façon.
- Une poignée d’exemples ont besoin de quelque chose en dehors d’un seul fichier : un second
  fichier, une crate venue d’internet, ou la sortie de `cargo test`. Nous les avons construits comme
  de vrais projets Cargo et nous les avons exécutés. Leur sortie dans le livre est ce qu’ils ont
  affiché.

Les versions utilisées : `rustc 1.97.0` et `cargo 1.97.0`, édition 2024, sous Linux 64 bits. Deux
figures utilisent des chiffres mesurés et le disent dans leur légende : les tailles des types
(Figure 5) et la croissance d’un `Vec` (Figure 13). Les chiffres de croissance sont un détail
d’implémentation de la bibliothèque standard et peuvent changer dans d’autres versions.

## Comment il a été construit

Le livre est écrit en Markdown, un fichier par chapitre. Un petit script de construction le
transforme en quatre formes : un PDF, une page web unique qui fonctionne hors ligne, un livre
numérique (EPUB), et des pages Markdown simples dans le style de la documentation de rust-anything.
Les figures sont dessinées par un script sous forme de fichiers SVG, avec une version sombre pour
les lecteurs qui utilisent le mode sombre. Les polices sont IBM Plex Sans et IBM Plex Mono (licence
SIL Open Font License), avec une police à empattements pour les titres.

## Erreurs et corrections

Si vous trouvez une erreur, une phrase confuse, ou un exemple qui ne compile plus avec une version
plus récente de Rust, c’est un bogue du livre. Le script de construction facilite la correction :
modifiez le Markdown, lancez la construction, et tous les exemples sont vérifiés de nouveau.

## Auteur

Écrit par [erKam Yaman](https://github.com/erkamyaman), fait en Türkiye. Retrouvez l’auteur et le
projet ici :

| Où               | Lien                                                                       |
|------------------|----------------------------------------------------------------------------|
| GitHub           | [github.com/erkamyaman](https://github.com/erkamyaman)                     |
| X                | [x.com/erkamyaman_ng](https://x.com/erkamyaman_ng)                         |
| X, Rust Anything | [x.com/RustAnything](https://x.com/RustAnything)                           |
| LinkedIn         | [linkedin.com/in/erkamyaman](https://www.linkedin.com/in/erkamyaman)       |
| Bluesky          | [bsky.app/profile/erkamyaman.dev](https://bsky.app/profile/erkamyaman.dev) |
| Discord          | [discord.gg/FXhUEA8eBR](https://discord.gg/FXhUEA8eBR)                     |
| Web              | [rustanything.ai](https://rustanything.ai)                                 |
