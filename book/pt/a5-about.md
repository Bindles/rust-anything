<!-- i18n: source=3a447e01 status=draft -->

# Sobre este livro

<div class="lede">

Como Rust para todos foi feito, no que ele se baseia, com que grau de certeza e o que não
conseguimos verificar. Achamos que um livro que ensina também deve mostrar o próprio trabalho.

</div>

## No que ele se baseia

- **A documentação oficial do Rust.** *The Rust Programming Language* (a cópia que acompanha o Rust
  1.97) serviu para planejar a ordem e a cobertura. Percorremos o sumário e os títulos de todos os
  capítulos de 1 a 10, e lemos com atenção os capítulos sobre posse e empréstimo, já que é onde os
  iniciantes mais sofrem. Não lemos todas as páginas. Os exemplos deste livro são nossos, e todos
  foram executados.
- **O artigo da Anthropic [Migrating the Claude API to
  Rust](https://www.anthropic.com/research/migrating-api-to-rust)** (novembro de 2026). Usamos o
  artigo de duas maneiras. Os resultados em *Leia isto primeiro* vêm dele, e os números (cerca de
  70% menos CPU por requisição, mais de 80% menos memória por requisição, cerca de 20% menos no
  tempo mediano até o primeiro token) foram conferidos duas vezes na página. Também aprendemos com a
  maneira como ele é escrito: títulos simples, uma figura por ideia, figuras numeradas e mencionadas
  no texto, legendas que dizem a conclusão, notas honestas sobre o que uma figura não mostra e um
  tom calmo, com números reais.
- **Pesquisas sobre como os iniciantes aprendem.** Descritas abaixo.

Rust para todos é um livro do [Rust Anything](https://rustanything.ai), o conjunto de ferramentas
que leva um app para o Rust peça por peça e confere que ele continua se comportando do mesmo jeito.
Não tem vínculo com a Anthropic, a Rust Foundation, o projeto Rust nem a Brown University.

## O método de ensino e as evidências

Escolhemos um método antes de escrever, a partir das pesquisas abaixo. Onde a evidência é fraca,
dizemos isso.

| Princípio                                                                               | O que fizemos                                                                                                                                         | Fonte principal                                                                                                                    | Quão forte                                                                                                                                                                                                                                                                                |
|-----------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Testar a si mesmo e espaçar a prática funcionam melhor que reler.                       | A seção *Teste-se* em cada capítulo, com perguntas de capítulos anteriores misturadas. As respostas ficam no final do livro, não debaixo da pergunta. | Dunlosky, Rawson, Marsh, Nathan e Willingham (2013), *Psychological Science in the Public Interest*                                | Testar a si mesmo e espaçar a prática foram classificados como de “alta utilidade” nessa revisão. Ela estudou sobretudo fatos, não programação. Misturar perguntas antigas é intercalação, que tem apoio mais fraco.                                                                      |
| Ler e prever o código antes de escrevê-lo.                                              | As caixas *Palpite primeiro*, depois *Experimente*, depois *Crie*.                                                                                    | Sentance, Waite e Kallia (2019), a abordagem PRIMM, *Computer Science Education*                                                   | Um arcabouço bem fundamentado. As avaliações em sala de aula foram positivas, mas, até onde vimos, não foram ensaios controlados.                                                                                                                                                         |
| Os iniciantes aprendem com exemplos resolvidos, e o benefício diminui com a habilidade. | Exemplos completos no começo, exercícios abertos mais longos depois.                                                                                  | A teoria da carga cognitiva de Sweller (não conferimos de novo qual artigo citar); Kalyuga (2007), *Educational Psychology Review* | Bem estabelecido para iniciantes, e o benefício se inverte conforme a habilidade cresce. Lemos só os resumos.                                                                                                                                                                             |
| Dar nome aos passos de um exemplo ajuda as pessoas a resolver problemas novos.          | Os passo a passo nomeiam cada parte do código, em ordem.                                                                                              | Margulieux, Catrambone e Guzdial (2016), *Computer Science Education*                                                              | Promissor para quem está começando em programação.                                                                                                                                                                                                                                        |
| Ensinar o modelo mental, não só a sintaxe.                                              | Figuras da pilha e da heap, e as mesmas figuras de posse reaproveitadas em todos os capítulos.                                                        | Sorva (2013), *ACM Transactions on Computing Education*, sobre “máquinas nocionais”                                                | Uma revisão muito citada que defende a ideia. Não é um experimento. Lemos o resumo.                                                                                                                                                                                                       |
| A posse precisa de um modelo, e uma visão de permissões ajuda.                          | O [capítulo 5](05-borrowing.md) explica o empréstimo como permissões que um empréstimo tira e devolve.                                                | Crichton, Gray e Krishnamurthi (2023), OOPSLA                                                                                      | Um estudo feito pelos próprios autores do modelo, que relata notas melhores em um teste de posse (um efeito de tamanho moderado) para os leitores do capítulo reescrito. Pelo que entendemos dos resumos, ele comparou leitores de duas versões do livro e não foi um ensaio randomizado. |
| Muitos leitores do livro oficial do Rust desistem na posse.                             | Os [capítulos 4](04-ownership.md) e [5](05-borrowing.md) recebem o maior cuidado, mais figuras e mais prática.                                        | Crichton e Krishnamurthi (2024), OOPSLA, um estudo com mais de 60.000 leitores                                                     | Um estudo grande. Zhu et al. (2022), ICSE, estudou o que as pessoas que programam em Rust acham difícil, mas não conseguimos ler as conclusões, então não nos apoiamos nele para isso.                                                                                                    |
| Reordenar código é uma prática eficiente.                                               | *Coloque as linhas em ordem*, sem linhas extras.                                                                                                      | Hou, Ericson e Wang (2023), ITiCSE; Harms, Chen e Kelleher (2016), ICER                                                            | Os problemas de Parsons deram o mesmo aprendizado mais rápido, não mais aprendizado, em estudantes de graduação. As linhas extras “distratoras” custaram eficiência para novatos jovens, embora trabalhos posteriores discordem. Deixamos de fora para manter a simplicidade.             |
| Os erros do compilador podem ensinar, mas a evidência é mista.                          | Todo erro é real e é explicado com a ideia por trás dele, não só com a mensagem.                                                                      | Becker (2016); Pettit e Homer (2017)                                                                                               | Mista: um encontrou menos erros, o outro nenhum benefício, ambos com iniciantes em Java. Não encontramos nenhum estudo sobre isso para o Rust.                                                                                                                                            |

### O que não conseguimos verificar

O ambiente isolado usado para escrever este livro conseguia ler resultados de busca e algumas
páginas da web, mas não o texto completo da maioria dos artigos, nem a edição Brown do livro do
Rust. Portanto:

- Lemos **resumos e sínteses** dos artigos acima, e não todos os artigos completos. Os números deles
  são de segunda mão, e este livro não cita nenhum.
- **Não lemos a edição Brown** do livro. O que dizemos sobre ela vem dos artigos de pesquisa que a
  descrevem.
- **Nenhum estudo testou exatamente esta combinação de métodos.** O padrão dos capítulos é um
  projeto nosso, feito a partir das partes acima. Se ele funcionar para você, ou não, queremos
  saber.
- A afirmação de que o Rust é mais difícil de aprender que algumas linguagens vem de pesquisas com
  quem está aprendendo. É uma percepção, e pode ser diferente para você.

## Como o código foi verificado

Todo programa deste livro foi compilado com um compilador de verdade e, quando termina normalmente,
executado, e a saída foi comparada com o texto. O mesmo programa que constrói o livro faz isso, e a
construção falha se algo for diferente. Em números:

- Programas que devem compilar e dar a saída impressa: verificados por execução.
- Programas que devem falhar: verificados quanto à falha, e cada linha do erro mostrado no livro
  precisa aparecer na mensagem do compilador de verdade. Encurtamos mensagens longas, mas nunca
  mudamos uma linha.
- Programas que devem entrar em pânico ou falhar em um teste: verificados do mesmo jeito.
- Um punhado de exemplos precisa de algo fora de um único arquivo: um segundo arquivo, um crate da
  internet ou a saída do `cargo test`. Montamos esses exemplos como projetos Cargo de verdade e os
  executamos. A saída deles no livro é o que eles imprimiram.

As versões usadas: `rustc 1.97.0` e `cargo 1.97.0`, edição 2024, em Linux de 64 bits. Duas figuras
usam números medidos e dizem isso nas legendas: os tamanhos dos tipos (Figura 5) e o crescimento de
um `Vec` (Figura 13). Os números de crescimento são um detalhe de implementação da biblioteca padrão
e podem mudar em outras versões.

## Como ele foi construído

O livro é escrito em Markdown, com um arquivo para cada capítulo. Um pequeno script de construção o
transforma em quatro formatos: um PDF, uma única página web que funciona offline, um e-book (EPUB) e
páginas Markdown simples no estilo da documentação do rust-anything. As figuras são desenhadas por
um script como arquivos SVG, com uma versão escura para quem usa o modo escuro. As fontes são IBM
Plex Sans e IBM Plex Mono (SIL Open Font License), com uma fonte serifada para os títulos.

## Erros e correções

Se você encontrar um erro, uma frase que confundiu você ou um exemplo que não compila mais com um
Rust mais novo, isso é um bug do livro. O script de construção facilita a correção: mude o Markdown,
execute a construção, e todos os exemplos são verificados de novo.

## Autor

Escrito por [erKam Yaman](https://github.com/erkamyaman), feito na Turquia. Encontre o autor e o
projeto aqui:

| Onde             | Link                                                                       |
|------------------|----------------------------------------------------------------------------|
| GitHub           | [github.com/erkamyaman](https://github.com/erkamyaman)                     |
| X                | [x.com/erkamyaman_ng](https://x.com/erkamyaman_ng)                         |
| X, Rust Anything | [x.com/RustAnything](https://x.com/RustAnything)                           |
| LinkedIn         | [linkedin.com/in/erkamyaman](https://www.linkedin.com/in/erkamyaman)       |
| Bluesky          | [bsky.app/profile/erkamyaman.dev](https://bsky.app/profile/erkamyaman.dev) |
| Discord          | [discord.gg/FXhUEA8eBR](https://discord.gg/FXhUEA8eBR)                     |
| Web              | [rustanything.ai](https://rustanything.ai)                                 |
