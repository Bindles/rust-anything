<!-- i18n: source=e6fe90b8 status=draft -->

# Referências e empréstimo

<div class="lede">

O último capítulo terminou com um problema: entregar um valor a uma função significa perdê-lo. A
solução é deixar a função *pegar* o valor *emprestado*. O empréstimo (borrowing) tem uma regra
simples, e a maioria dos erros de empréstimo que você vai ver vem de quebrá-la.

</div>

> **O que você vai aprender.**
>
> - Como o `&` permite que o código olhe para um valor sem ser dono dele.
> - Como o `&mut` permite que o código mude um valor emprestado, e por que só pode existir um de
>   cada vez.
> - A regra: muitos leitores, ou um só escritor, nunca os dois.
> - O que é uma fatia (slice) e por que `&str` é o tipo certo para parâmetros de texto.

## Empréstimo: olhar, não levar

Uma **referência** é um endereço que você pode seguir para chegar a um valor que tem outro dono.
Você cria uma com `&`. Criar uma referência se chama **pegar emprestado**: como um livro de uma
biblioteca, você pode usá-lo, e precisa devolvê-lo. Você não é o dono.

Compare este programa com o desajeitado do fim do [capítulo 4](04-ownership.md):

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

**Saída**

``` text
'Ada Lovelace' has 12 bytes
```

Duas pequenas marcas fazem todo o trabalho. `&name` na chamada *empresta* `name` à função.
`s: &String` na assinatura diz que o parâmetro é uma referência a uma `String`. Quando `length`
termina, `s` sai do escopo, mas não é dono do texto, então nada é descartado. Depois da chamada,
`main` continua sendo dono de `name` e pode imprimi-lo.

A palavra *emprestado* é exata. O dono continua sendo o dono o tempo todo.

## Mudando um valor emprestado

> **Palpite primeiro.**
>
> Esta função tenta acrescentar um ponto de exclamação à string emprestada. Vai compilar?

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

**O que o compilador diz**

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

Uma referência `&` simples é somente de leitura, do mesmo jeito que uma variável é fixa, a menos que
você escreva `mut`. Para mudar um valor emprestado, você precisa de uma **referência mutável**,
`&mut`. A variável, a chamada e o parâmetro precisam dizer isso:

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

**Saída**

``` text
hi!!
```

Três lugares dizem `mut`: a variável (`let mut s`), a chamada (`&mut s`) e o parâmetro
(`&mut String`). Isso é de propósito. Quem lê consegue ver, só pela chamada, que `s` pode mudar.

## A regra: muitos leitores, ou um só escritor

Aqui está a regra que torna as referências do Rust seguras. A qualquer momento, você pode ter:

- **qualquer número de referências `&`** (leitores), **ou**
- **exatamente uma referência `&mut`** (um escritor),

e nunca as duas ao mesmo tempo.

É a mesma ideia de um quadro de avisos. Muitas pessoas podem lê-lo juntas. Enquanto uma pessoa o
está repintando, ninguém mais deveria lê-lo nem pintá-lo, porque veria uma bagunça. O Rust verifica
essa regra quando o programa é compilado, então ela nunca custa nada em tempo de execução.

Vamos quebrá-la. (Figura 10 mostra a ideia primeiro.)

<figure>
<img src="figures/borrow-timeline.svg"
alt="Figura 10. O que você pode fazer com v, linha a linha. Enquanto a referência first está viva (a segunda e a terceira linhas do exemplo), v pode ser lido, mas não alterado. Depois do último uso de first, v pode ser usado por completo de novo." />
<figcaption aria-hidden="true"><strong>Figura 10.</strong> O que você pode fazer com v, linha a
linha. Enquanto a referência first está viva (a segunda e a terceira linhas do exemplo), v pode ser
lido, mas não alterado. Depois do último uso de first, v pode ser usado por completo de
novo.</figcaption>
</figure>

> **Palpite primeiro.**
>
> `first` é uma referência ao primeiro item de `v`. Depois `v` muda, e depois `first` é impresso.
> Vai compilar? Se você acha que não, qual linha o compilador aponta como culpada?

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

**O que o compilador diz**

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

Por que isso é perigoso? O `push` pode precisar de mais espaço, então pode mover todos os números
para outro lugar da memória e liberar o lugar antigo. Aí `first` apontaria para memória liberada. Em
C ou C++, isso compila e às vezes trava. Em Rust, o programa não compila.

O erro de novo conta uma história, com três linhas: onde o leitor foi criado (linha 3), onde o
escritor tenta começar (linha 4) e onde o leitor é **usado de novo** (linha 5). Essa última linha é
a importante. Um empréstimo dura do ponto em que é criado até o seu **último uso**, não até o fim do
bloco. Mova o `println!` para antes do `push` e o programa compila:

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

**Saída**

``` text
1
[1, 2, 3, 4]
```

Dois escritores ao mesmo tempo quebram a mesma regra:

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

**O que o compilador diz**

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

> **A imagem para guardar.**
>
> **Pense em cada variável como tendo permissões.** Uma variável `mut` que é dona do valor pode
> *ler*, *escrever* e *possuir*. Enquanto uma referência `&` a ela está viva, ela perde o direito de
> escrever e o direito de se desfazer do valor (movê-lo ou descartá-lo). Enquanto uma referência
> `&mut` está viva, ela perde tudo até que essa referência termine. Quando o último uso de uma
> referência já passou, as permissões voltam.
>
> Essa maneira de pensar vem de uma pesquisa da Universidade Brown, em que leitores de um capítulo
> que ensinava a posse como permissões tiveram notas mais altas em um teste sobre posse do que
> leitores do capítulo original (Crichton, Gray e Krishnamurthi, 2023). Nós a usamos do mesmo jeito
> na figura acima.

> **Vem de outra linguagem?.**
>
> - **C e C++:** uma referência do Rust é como um ponteiro ou uma referência do C++, só que é sempre
>   válida e o compilador verifica a regra acima. Os bugs que ela evita são a invalidação de
>   iteradores, o uso depois da liberação da memória (use after free) e as corridas de dados (data
>   races).
> - **Python, JavaScript, Java:** nessas linguagens, toda variável de objeto já é uma referência, e
>   qualquer parte do código pode mudar o objeto a qualquer momento. O Rust faz você dizer quem pode
>   mudar o quê, e verifica isso.

## Uma referência não pode viver mais do que o seu dono

Existe mais uma garantia. Uma referência nunca pode apontar para algo que já foi descartado.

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

**O que o compilador diz**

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

`x` vive só dentro das chaves internas. Quando o bloco termina, `x` é descartado. `r` então
apontaria para o nada. O Rust rejeita este programa. Em C, ele compila e imprime lixo, ou trava.

## Fatias: uma janela para os dados

Uma **fatia** (slice) é uma referência a uma parte de uma sequência. Ela guarda um ponteiro para o
início e um tamanho, e não é dona de nada.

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

**Saída**

``` text
hello|world
[20, 30, 40]
```

`&text[0..5]` significa “os bytes de 0 até 5, sem incluir o 5”. O tipo de `hello` é `&str`: *um
pedaço emprestado de texto*. O tipo de `middle` é `&[i32]`: *um pedaço emprestado de um array de
`i32`*.

As fatias corrigem um bug de verdade. Aqui está uma função que encontra a primeira palavra
retornando a **posição** do primeiro espaço:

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

**Saída**

``` text
end = 5, but s is now ""
```

O programa compila, e está errado. `end` é um número sem ligação nenhuma com `s`, então continua
sendo `5` depois que `s` é esvaziada. Usá-lo para fatiar `s` causaria um pânico, porque `5` está
além do fim de uma string vazia. O compilador não tem como saber que o `5` pertence a `s`. Retorne
uma fatia:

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

**O que o compilador diz**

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

Agora a mesma regra de antes pega o bug. `word` é um leitor de `s`, e `clear` é um escritor,
enquanto o leitor ainda vai ser usado. Um erro que era silencioso agora é um erro de compilação, com
uma mensagem que diz por quê.

(Nesta função, `&s[..i]` significa “do início até `i`”. O tipo de retorno `&str` tem uma ligação
escondida com o parâmetro: o resultado pega emprestado de `s`. O compilador preenche isso sozinho em
casos simples como este. Falamos mais sobre isso no [Apêndice D](a4-next-steps.md).)

### Use `&str` nos parâmetros de texto

Literais de string, como `"hello"`, têm o tipo `&str`: são fatias do próprio programa. O tipo
completo deles é `&'static str`, em que `'static` significa que o texto dura tanto quanto o
programa. Uma função que recebe `&str` aceita um literal, uma parte de uma `String` e uma `String`
inteira emprestada com `&`:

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

**Saída**

``` text
LITERAL
RUST
RU
```

Então prefira `&str` a `&String`, e `&[T]` a `&Vec<T>`, nos parâmetros que você só lê. A sua função
passa a poder ser usada em mais lugares, e isso não custa nada.

## Coloque as linhas em ordem

> **Coloque as linhas em ordem.**
>
> Este programa empresta uma `String` a uma função que acrescenta uma palavra ao final dela e depois
> a imprime. Coloque as linhas em ordem.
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

## Experimente

> **Experimente.**
>
> 1.  No exemplo de `first` e `push`, mova `v.push(4)` para antes de `let first = &v[0];`. Compila?
>     Por quê?
> 2.  Crie duas referências `&` para a mesma `String` ao mesmo tempo e imprima as duas. Isso
>     funciona. Por que não quebra a regra?
> 3.  Crie uma `&` e uma `&mut` para o mesmo valor e depois use as duas. Leia o erro.
> 4.  Passe uma fatia de um array para uma função que tem o parâmetro `numbers: &[i32]`.

## Crie

> **Crie.**
>
> Escreva `fn longest_word(text: &str) -> &str`, que retorna a palavra mais longa de um texto. Use
> `text.split_whitespace()` para percorrer as palavras. Depois chame a função com um literal e com
> uma `String`.
>
> Escreva `fn make_loud(s: &mut String)`, que transforma o texto em letras maiúsculas no próprio
> lugar. (Use `*s = s.to_uppercase();`. O `*` significa “o valor para o qual `s` aponta”.)

## Teste-se

> **Teste-se.**
>
> 1.  Qual é a diferença entre `&` e `&mut`?
> 2.  Diga a regra do empréstimo em uma frase.
> 3.  Por que `let first = &v[0]; v.push(4); println!("{first}");` é um erro?
> 4.  Qual é o tipo de `"hello"`?
> 5.  Por que `fn count(text: &str)` é melhor do que `fn count(text: &String)`?
> 6.  *Do [capítulo 4](04-ownership.md):* Depois de `let b = a;`, com `a` sendo uma `String`, por
>     que você não consegue imprimir `a`?
> 7.  *Do [capítulo 3](03-functions-and-control-flow.md):* O que uma função retorna se a última
>     linha dela é `x + 1;`?
>
> [As respostas estão no final do livro.](answers.md#answers-05-borrowing)

> **Resumo.**
>
> - `&x` pega emprestado sem possuir. `&mut x` pega emprestado com permissão para mudar.
> - Muitos leitores, ou um só escritor, nunca os dois. Um empréstimo dura até o seu último uso.
> - Uma referência nunca pode viver mais do que o valor para o qual aponta.
> - Uma fatia (`&str`, `&[T]`) é uma janela emprestada para uma sequência.
> - **A imagem para guardar:** toda variável tem permissões (ler, escrever, possuir), e os
>   empréstimos tiram algumas delas até terminarem.
