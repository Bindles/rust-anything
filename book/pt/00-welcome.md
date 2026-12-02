<!-- i18n: source=698390e4 status=draft -->

# Leia isto primeiro

<div class="lede">

Rust é uma linguagem que pega categorias inteiras de bugs antes mesmo de o seu programa rodar. Este
livro ensina a parte de Rust de que você precisa para escrever programas de verdade, em linguagem
simples, uma ideia de cada vez.

</div>

## Para quem é este livro

Este livro é para dois tipos de leitor.

- **Você está começando a programar.** Nada aqui pressupõe que você já tenha escrito código. Cada
  palavra nova é explicada na primeira vez em que aparece, e há um glossário no final.
- **Você já programa em outra linguagem.** Você vai avançar mais rápido. Procure as caixas chamadas
  *Vem de outra linguagem?*. Elas comparam Rust com Python, JavaScript, Java e C ou C++.

Paramos antes do material avançado. Você não vai encontrar código `unsafe`, programação assíncrona,
macros escritas por você, threads nem as regras completas dos tempos de vida (lifetimes). Tudo isso
é real e útil, mas fica mais fácil depois que o básico já parece natural. O [Apêndice
D](a4-next-steps.md) lista esses assuntos como seus próximos passos.

Ao terminar, você será capaz de ler a maior parte do código Rust de nível iniciante, escrever
pequenos programas de linha de comando e entender as mensagens de erro do compilador. Essa última
habilidade é a mais importante. Em Rust, o compilador é um professor rigoroso, e você vai passar
muito tempo conversando com ele.

## Por que aprender Rust?

A maioria dos programas é escrita em linguagens que verificam muito pouco antes de rodar. Você
descobre os erros depois, quando um usuário os encontra. O Rust verifica mais coisas logo de início.
Ele se recusa a compilar um programa que poderia ler memória já liberada, ou mudar um valor enquanto
outra parte do código o está lendo. Isso torna as primeiras semanas mais difíceis e os anos
seguintes mais tranquilos.

Um exemplo recente vem da Anthropic. A equipe de engenharia migrou a Messages API, o serviço por
trás do Claude, de Python para Rust. A equipe relata que a versão em Rust usa cerca de 70% menos CPU
por requisição e mais de 80% menos memória por requisição, e que a mediana do tempo até o primeiro
token caiu cerca de 20% (Figura 1). Vale a pena ler o artigo completo: [Migrating the Claude API to
Rust](https://www.anthropic.com/research/migrating-api-to-rust).

<figure>
<img src="figures/anthropic-results.svg"
alt="Figura 1. Resultados relatados da migração da Anthropic de Python para Rust. As linhas foram medidas em períodos e lugares diferentes, então leia-as como três resultados separados, não como uma nota única." />
<figcaption aria-hidden="true"><strong>Figura 1.</strong> Resultados relatados da migração da
Anthropic de Python para Rust. As linhas foram medidas em períodos e lugares diferentes, então
leia-as como três resultados separados, não como uma nota única.</figcaption>
</figure>

Tenha cuidado com essa história. Ela descreve um serviço enorme, escrito e verificado por uma equipe
grande, e a própria equipe diz que a parte difícil não foi escrever o Rust. A parte difícil foi
provar que o código novo se comportava exatamente como o antigo. Para a maioria dos leitores deste
livro, velocidade não é o principal motivo para aprender Rust. Os motivos principais são mais
simples:

- **Menos surpresas.** Famílias inteiras de bugs não podem acontecer em Rust seguro.
- **Boas mensagens de erro.** O compilador diz o que está errado e, muitas vezes, como corrigir.
- **Uma ferramenta para tudo.** O `cargo` compila, executa, testa e gerencia bibliotecas.
- **Roda em todo lugar.** Ferramentas de linha de comando, servidores web, jogos, celulares e o
  navegador.

Também é justo dizer que Rust é mais difícil de aprender do que Python ou JavaScript. Pesquisas com
quem aprende Rust, incluindo um estudo com mais de 60.000 leitores do livro oficial de Rust, mostram
que a posse (ownership) e o empréstimo (borrowing), assunto da Parte II, são o ponto em que muita
gente desiste ou trava. Por isso este livro dedica o maior cuidado a essa parte.

## Como este livro ensina

Não escolhemos o método de ensino por palpite. Lemos o que a pesquisa diz que funciona para
iniciantes e usamos isso. Aqui vai a versão curta. A lista completa, com as fontes e o grau de
certeza de cada ponto, está no [Apêndice E](a5-about.md).

1.  **Dê um palpite antes de olhar.** Você prevê o que um programa faz e depois o executa. Até um
    palpite errado ajuda a fixar a resposta certa. Educadores chamam isso de *Predict, Run,
    Investigate, Modify, Make* (PRIMM).
2.  **Estude exemplos resolvidos e depois vá retirando o apoio.** Iniciantes aprendem mais com um
    exemplo pronto, com cada passo explicado, do que diante de uma página em branco. Conforme você
    melhora, os exemplos ficam mais curtos e os exercícios, mais longos.
3.  **Teste-se e volte às ideias antigas.** Lembrar de algo de cabeça ensina mais do que ler de
    novo. Cada conjunto de perguntas mistura ideias novas com antigas.
4.  **Desenhe a máquina.** Muitos erros vêm de uma imagem errada do que o computador está fazendo.
    Desenhamos a memória logo no começo e continuamos usando as mesmas imagens.
5.  **Trate os erros como informação.** Você vai ver erros reais do compilador, copiados direto
    dele, com cada parte explicada.

Toda ideia passa pelos mesmos seis passos (Figura 2).

<figure>
<img src="figures/learning-loop.svg"
alt="Figura 2. O ciclo usado em todas as seções. Os passos 1 e 5 pedem que você lembre ou dê um palpite antes de ver a resposta. Isso é de propósito." />
<figcaption aria-hidden="true"><strong>Figura 2.</strong> O ciclo usado em todas as seções. Os
passos 1 e 5 pedem que você lembre ou dê um palpite antes de ver a resposta. Isso é de
propósito.</figcaption>
</figure>

## Como ler um capítulo

Cada capítulo começa com uma lista curta do que você vai aprender. Depois disso, as caixas dizem o
que fazer.

| Caixa                       | O que ela pede de você                                                     |
|-----------------------------|----------------------------------------------------------------------------|
| **Palpite primeiro**        | Pare. Diga ou escreva o que você acha que acontece. Depois continue lendo. |
| **Experimente**             | Mude o exemplo e execute de novo. Quebrar o código é permitido.            |
| **Crie**                    | Escreva um programinha a partir de um arquivo em branco. Há dicas.         |
| **Teste-se**                | Responda de memória. As respostas estão no final do livro.                 |
| **Atenção**                 | Um erro que muitos iniciantes cometem.                                     |
| **Vem de outra linguagem?** | Uma comparação para quem já sabe programar.                                |
| **Resumo**                  | Uma lista curta para lembrar e, muitas vezes, uma imagem.                  |

Alguns capítulos também têm *Coloque as linhas em ordem*: um programa curto com as linhas
embaralhadas. Você descobre a ordem. Não há pegadinhas nem linhas sobrando.

Não pule as caixas. Só ler parece fácil e ensina pouco. As caixas parecem mais difíceis, e é nelas
que você aprende.

## Executando os exemplos

Todo exemplo de código deste livro foi compilado e executado com um compilador Rust de verdade
(versão 1.97, edição 2024) antes de ser impresso. Se um exemplo mostra uma saída, essa é a saída que
o programa produziu. Se mostra um erro, esse é o erro que o compilador imprimiu.

Você pode copiar qualquer exemplo com o mouse, mas não precisa. Na edição web, todo bloco de código
tem um botão Copiar. A pasta `code/`, ao lado deste livro, guarda cada programa como um arquivo,
para você abrir no seu editor.

Os comandos de terminal aparecem sozinhos, sem `$` na frente, para você colar direto no terminal. A
saída deles fica em uma caixa separada, logo abaixo.

**Terminal**

``` bash
rustc --version
```

**Saída**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
```

O número da sua versão vai ser diferente, e tudo bem. Qualquer versão a partir da 1.85 funciona com
este livro.

## O caminho

São treze capítulos em quatro partes (Figura 3). Você já consegue escrever programas úteis depois do
[capítulo 7](07-enums-and-match.md). Os [capítulos 8](08-collections.md) a
[13](13-project-wordfreq.md) transformam essas ideias em ferramentas de verdade, e o [capítulo
13](13-project-wordfreq.md) constrói uma do começo ao fim.

<figure>
<img src="figures/book-map.svg"
alt="Figura 3. O caminho por este livro. Os capítulos 4 e 5 são os que merecem ser lidos com calma." />
<figcaption aria-hidden="true"><strong>Figura 3.</strong> O caminho por este livro. Os capítulos 4 e
5 são os que merecem ser lidos com calma.</figcaption>
</figure>

> **Dica.**
>
> Planeje uma sessão curta por dia em vez de uma sessão longa por semana. Recuperar o que se
> aprendeu funciona melhor quando você deixa um tempo entre as tentativas. De vinte a quarenta
> minutos por dia bastam.

Quando estiver pronto, vire a página e instale o Rust.
