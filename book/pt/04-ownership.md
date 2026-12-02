<!-- i18n: source=5b41a157 status=draft -->

# Posse

<div class="lede">

Esta é a ideia que torna o Rust diferente de todas as linguagens que você talvez conheça. Leva um
tempo para enxergá-la. Leia este capítulo devagar, execute todos os exemplos e espere ter que lê-lo
duas vezes. Isso é normal e não é sinal de que você está indo mal.

</div>

> **O que você vai aprender.**
>
> - Onde os valores ficam na memória: a pilha (stack) e a heap.
> - As três regras da posse (ownership).
> - O que é um *movimento* (move) e por que o compilador impede você de usar um valor movido.
> - A diferença entre mover, copiar e clonar.
> - O que acontece quando você passa um valor para uma função.

## O problema que a posse resolve

Todo programa precisa de memória para os seus dados. Parte dessa memória é pedida enquanto o
programa roda, por exemplo quando você lê um arquivo ou monta uma lista a partir do que o usuário
digitou. Alguém precisa devolver a memória quando ela não é mais necessária. Há três jeitos comuns
de fazer isso.

- **Um coletor de lixo** (Java, Go, JavaScript e, de forma parecida, Python). Uma parte do ambiente
  de execução da linguagem procura os dados sem uso e os libera. É fácil para você, mas custa tempo
  e memória enquanto o programa roda.
- **À mão** (C, C++). Você mesmo libera a memória. É rápido, e também é fácil errar: se liberar cedo
  demais, você usa dados que já não existem; se liberar duas vezes, corrompe a memória; se esquecer,
  a memória vaza.
- **Posse** (Rust). Um pequeno conjunto de regras, verificado pelo compilador, decide quando cada
  pedaço de memória é liberado. Não há coletor nem `free` manual. Se o seu código quebra uma regra,
  ele não compila.

O preço do jeito do Rust é que você precisa aprender as regras. O resto deste capítulo são essas
regras.

## Dois lugares para os dados: a pilha e a heap

O computador guarda os seus dados em dois lugares. Você só precisa de uma imagem aproximada de cada
um.

A **pilha** (stack) é rápida e organizada. Pense em uma pilha de pratos. Você só pode colocar um
prato por cima e tirar um de cima. Toda variável com tamanho conhecido de antemão, como um `i32`,
mora aqui. Quando uma função termina, os pratos dela são removidos.

A **heap** é um grande espaço aberto. Quando você precisa de lugar para algo cujo tamanho não se
conhece de antemão, como um texto digitado por um usuário, você pede um pedaço da heap e recebe o
endereço dele. Esse endereço é pequeno e tem tamanho fixo, então pode ficar na pilha. Os dados para
os quais ele aponta continuam na heap até alguém liberá-los.

Uma `String` usa os dois (Figura 6). Na pilha, ela guarda três campos pequenos: um ponteiro para os
caracteres, quantos ela tem agora (o *tamanho*, length) e quanto espaço ela reservou (a
*capacidade*, capacity). Os caracteres em si ficam na heap.

<figure>
<img src="figures/stack-heap.svg"
alt="Figura 6. Uma String vive em dois lugares. A parte pequena, de tamanho fixo, fica na pilha e aponta para o texto que está na heap." />
<figcaption aria-hidden="true"><strong>Figura 6.</strong> Uma String vive em dois lugares. A parte
pequena, de tamanho fixo, fica na pilha e aponta para o texto que está na heap.</figcaption>
</figure>

Esta é a imagem para guardar na cabeça pelo resto do capítulo. A posse trata principalmente da parte
da heap: *quem é responsável por liberá-la?*

## As três regras

> **A imagem para guardar.**
>
> 1.  Cada valor tem um **dono**: por enquanto, uma variável.
> 2.  Só pode haver **um dono de cada vez**.
> 3.  Quando o dono **sai do escopo**, o valor é **descartado**: a memória dele é liberada.

O *escopo* é a parte do código em que uma variável existe. Ele começa no `let` e termina na chave de
fechamento `}` do bloco em que a variável está.

Você pode ver essas regras em ação. Este programa define um tipo pequeno que imprime uma mensagem
quando é descartado. Não tente entender ainda como o tipo foi escrito. Apenas leia a saída.

> **Palpite primeiro.**
>
> Três valores são criados: `a`, `b` e `c`. Em que ordem você acha que as linhas “drop” aparecem?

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

**Saída**

``` text
inner block ends
drop b
main ends
drop c
drop a
```

`b` é descartado assim que o bloco dele termina. No fim de `main`, os valores são descartados na
ordem **inversa** da criação: primeiro `c`, depois `a`. Você nunca escreveu uma linha para liberar
nada. O Rust inseriu a chamada para você, na chave de fechamento.

## Movendo um valor

Agora vem a parte que surpreende as pessoas. Aqui está um programa com números:

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");
}
```

**Saída**

``` text
x = 5, y = 5
```

As duas variáveis podem ser usadas. Agora o mesmo formato, com uma `String`.

> **Palpite primeiro.**
>
> Este programa compila? Só há duas respostas possíveis, e você já conhece as três regras.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;

    println!("{s1}, world!");
}
```

**O que o compilador diz**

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

Não compila. Leia o erro como uma história (Figura 7): `s1` nasceu na linha 2, foi *movida* na linha
3 e foi usada na linha 5, depois de já ter ido embora.

<figure>
<img src="figures/error-anatomy.svg"
alt="Figura 7. As partes de um erro do compilador, usando o erro acima. As linhas longas foram encurtadas. Leia os números em ordem: o que aconteceu, onde, como começou, onde o valor foi movido, qual linha quebrou a regra e uma correção sugerida." />
<figcaption aria-hidden="true"><strong>Figura 7.</strong> As partes de um erro do compilador, usando
o erro acima. As linhas longas foram encurtadas. Leia os números em ordem: o que aconteceu, onde,
como começou, onde o valor foi movido, qual linha quebrou a regra e uma correção
sugerida.</figcaption>
</figure>

Por que `s1` sumiu? Veja o que `let s2 = s1;` faz com a memória (Figura 8). O Rust copia os três
campos pequenos da pilha: ponteiro, tamanho e capacidade. Ele **não** copia o texto da heap, porque
isso poderia ser lento se o texto fosse grande. Agora `s1` e `s2` apontam para os mesmos dados da
heap. Se as duas pudessem continuar vivas, as duas tentariam liberá-los no final, e a memória seria
liberada duas vezes, o que é um bug grave.

As regras 1 e 2 evitam isso. Só pode haver um dono, então, depois da linha `let s2 = s1;`, o dono é
`s2`, e `s1` deixa de ser válida. Dizemos que o valor foi **movido** de `s1` para `s2`.

<figure>
<img src="figures/move.svg"
alt="Figura 8. O que let s2 = s1 faz. Só a parte pequena da pilha é copiada. A variável antiga aparece riscada, então só um dono vai liberar o texto da heap." />
<figcaption aria-hidden="true"><strong>Figura 8.</strong> O que let s2 = s1 faz. Só a parte pequena
da pilha é copiada. A variável antiga aparece riscada, então só um dono vai liberar o texto da
heap.</figcaption>
</figure>

Um movimento muda quem é responsável pela limpeza. O texto da heap não é copiado e nada é liberado.
Só a parte pequena da pilha é copiada (Figura 9).

<figure>
<img src="figures/ownership-timeline.svg"
alt="Figura 9. Quem é o dono do texto, linha a linha. A posse passa de s1 para s2 na segunda linha do exemplo, e a chave de fechamento de s2 libera a memória." />
<figcaption aria-hidden="true"><strong>Figura 9.</strong> Quem é o dono do texto, linha a linha. A
posse passa de s1 para s2 na segunda linha do exemplo, e a chave de fechamento de s2 libera a
memória.</figcaption>
</figure>

> **Vem de outra linguagem?.**
>
> - **Python e JavaScript:** `s2 = s1` cria dois nomes para o mesmo objeto, e os dois nomes
>   continuam válidos. O Rust não permite isso para dados que têm dono, porque não saberia quem
>   libera a memória.
> - **C++:** em C++, `s2 = s1` faz uma cópia. O `let s2 = s1;` do Rust se comporta como
>   `s2 = std::move(s1)`, só que nenhum construtor de movimento é executado e o compilador
>   **proíbe** usar `s1` depois.
> - **Java e Go:** você nunca pensa nisso, porque um coletor de lixo cuida de tudo. O Rust pede um
>   pouco de reflexão logo no começo e, em troca, não há coletor em tempo de execução.

## Copy: quando um movimento não é um movimento

Por que o exemplo com `i32` funcionou? Porque um inteiro fica todo na pilha. Ele não tem dados na
heap, então não há ninguém para liberar e nada para confundir. Um tipo assim é marcado como `Copy`:
atribuí-lo faz uma cópia de verdade, independente, e as duas variáveis continuam válidas.

Entre os tipos que você já conheceu, estes são `Copy`: todos os inteiros, os números de ponto
flutuante, `bool`, `char`, as referências `&`, e as tuplas e os arrays formados só por tipos `Copy`.
Uma `String` não é, porque ela é dona de dados na heap.

## Clone: uma cópia que você pede

Se você realmente quer duas `String`s separadas, diga isso com `.clone()`. Ele copia também os dados
da heap.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {s1}, s2 = {s2}");
}
```

**Saída**

``` text
s1 = hello, s2 = hello
```

Agora há dois donos de dois pedaços separados de dados na heap. A palavra `.clone()` no código é um
pequeno sinal: *isto pode ser caro.* O Rust nunca copia dados da heap pelas suas costas, e o
`.clone()` é o sinal de que isso está acontecendo.

> **Atenção.**
>
> Não conserte todo erro de posse acrescentando `.clone()`. Funciona, mas esconde a pergunta de
> verdade: *esta parte do código deve ser dona dos dados ou apenas olhar para eles?* O próximo
> capítulo dá uma resposta melhor.

## Posse e funções

Passar um valor para uma função funciona exatamente como o `let`. Ele é movido.

> **Palpite primeiro.**
>
> `takes` recebe uma `String`. Depois da chamada, `main` imprime `name`. Vai funcionar?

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

**O que o compilador diz**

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

`takes(name)` entregou a `String` à função. O parâmetro `s` da função virou o dono e, quando `takes`
terminou, `s` saiu do escopo e o texto foi descartado. Na linha 8, não sobrou nada para imprimir.

Olhe a `note` do compilador: *consider changing this parameter type to borrow instead* (“considere
mudar o tipo deste parâmetro para pegar emprestado”). Essa é a ideia do próximo capítulo.

Uma saída é devolver o valor, retornando-o:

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

**Saída**

``` text
Ada!
```

Funciona: `name` entra e um novo dono sai. Mas também fica desajeitado. Se você quer perguntar “qual
é o tamanho deste texto?”, não quer entregá-lo e recebê-lo de volta. Para isso, o Rust tem as
*referências*.

## Coloque as linhas em ordem

> **Coloque as linhas em ordem.**
>
> Este programa cria uma `String`, faz uma cópia independente, acrescenta `!` à cópia e imprime as
> duas. Coloque as linhas em ordem.
>
> ``` text
> println!("{a} {b}");
> let mut b = a.clone();
> }
> let a = String::from("hi");
> fn main() {
> b.push('!');
> ```

## Experimente

> **Experimente.**
>
> 1.  Remova o `.clone()` do exemplo do clone e leia o erro.
> 2.  Transforme `x` e `y` do exemplo dos números em `String`s e veja qual linha reclama.
> 3.  No exemplo `Noisy`, acrescente um quarto valor `_d` dentro de um novo bloco interno e preveja
>     a saída antes de executar.
> 4.  Troque `takes(name)` por `takes(name.clone())`. Compila. Essa é a correção certa, ou existe
>     uma melhor? (Guarde a sua resposta; o [capítulo 5](05-borrowing.md) volta a ela.)

## Teste-se

> **Teste-se.**
>
> 1.  Diga as três regras da posse.
> 2.  Depois de `let b = a;`, quando você ainda pode usar `a` e quando não pode?
> 3.  O que o `.clone()` faz que um movimento não faz?
> 4.  Quando um valor é descartado?
> 5.  O que acontece com `name` quando você chama `takes(name)`, se `takes` tem um parâmetro
>     `String`?
> 6.  *Do [capítulo 3](03-functions-and-control-flow.md):* Qual é o valor de um bloco cuja última
>     linha termina com ponto e vírgula?
>
> [As respostas estão no final do livro.](answers.md#answers-04-ownership)

> **Resumo.**
>
> - Cada valor tem um dono. Quando o dono sai do escopo, o valor é descartado.
> - Atribuir ou passar um valor que tem dono o **move**. A variável antiga não pode mais ser usada.
> - Tipos simples, que ficam só na pilha, como os números, são `Copy`, então são copiados.
> - O `.clone()` faz uma cópia de verdade, sob pedido.
> - **A imagem para guardar:** uma `String` é uma coisinha na pilha que aponta para um texto na
>   heap, e exatamente uma variável é dona dela.
