# Respostas

<a id="answers-01-hello-cargo"></a>

## Capítulo 1: Olá, Cargo

1.  O `rustc` é o compilador de um arquivo. O `cargo` é a ferramenta de compilação: ele cria
    projetos, executa o `rustc` por você, baixa bibliotecas e roda testes.
2.  `cargo check`.
3.  Que ela é uma macro, e não uma função comum.
4.  Linha 7, coluna 5 de `src/main.rs`.
5.  O Rust verifica o programa antes de ele rodar, para que um erro custe a você alguns segundos
    agora, e não uma falha mais tarde. Se há um erro, não existe programa para executar.

<a id="answers-02-values-and-variables"></a>

## Capítulo 2: Valores e variáveis

1.  `mut`, como em `let mut x = 1;`.
2.  O `mut` deixa uma mesma variável mudar de valor, e o tipo continua o mesmo. O sombreamento cria
    uma variável nova com o mesmo nome, então o tipo pode mudar. Use o sombreamento para transformar
    um valor em outra forma, como um texto em um número.
3.  `x` é `f64`. `y` é `i32`.
4.  Não. `5` é um inteiro e `2.5` é um número de ponto flutuante, e o Rust não os mistura. Escreva
    `let total: f64 = 5.0 + 2.5;` para que os números e o tipo declarado sejam todos de ponto
    flutuante.
5.  `cargo check`.
6.  Imprime um valor em formato de depuração, que funciona para tuplas, arrays e muitos outros
    tipos.

**Coloque as linhas em ordem.** `width` e `height` vêm antes de `area`, porque `area` usa os dois.
Todo o resto fica entre `fn main() {` e `}`.

``` rust
fn main() {
    let width = 3;
    let height = 4;
    let area = width * height;
    println!("area = {area}");
}
```

**Saída**

``` text
area = 12
```

<a id="answers-03-functions-and-control-flow"></a>

## Capítulo 3: Funções e controle de fluxo

1.  O compilador diz `mismatched types`: ele esperava `i32` e encontrou `()`. Remova o ponto e
    vírgula para que `a * b` seja a expressão retornada.
2.  `3`. A última linha não tem ponto e vírgula, então ela é o valor do bloco.
3.  Não. O intervalo `1..5` para antes do 5. Use `1..=5` para incluí-lo.
4.  A condição de um `if` precisa ser um `bool`. O Rust não trata números como verdadeiro ou falso,
    então um erro como `if x = 5` não passa despercebido.
5.  Ele sombreia `x`: o segundo `let` cria uma variável nova, e a antiga fica escondida. Funciona
    porque o sombreamento cria uma variável nova, e ela pode ter um tipo diferente.
6.  Escreva `let mut x = ...;`.

**Coloque as linhas em ordem.**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}");
        n -= 1;
    }
    println!("go!");
}
```

**Saída**

``` text
3
2
1
go!
```

<a id="answers-04-ownership"></a>

## Capítulo 4: Posse

1.  Cada valor tem um dono. Só há um dono de cada vez. Quando o dono sai do escopo, o valor é
    descartado.
2.  Você ainda pode usar `a` se o tipo dele for `Copy`, como um inteiro, um número de ponto
    flutuante, um `bool` ou um `char`. Não pode se ele for dono de dados da heap, como uma `String`,
    porque o valor foi movido para `b`.
3.  O `.clone()` faz uma cópia completa e independente, incluindo os dados da heap. Um movimento só
    muda o dono e não copia nenhum dado da heap.
4.  Quando o dono dele sai do escopo, ou seja, na chave de fechamento do bloco em que o dono vive.
    Se o valor foi movido, quem decide é o escopo do novo dono.
5.  A `String` é movida para dentro da função. `name` não pode mais ser usado em `main`, e o texto é
    descartado quando `takes` termina, a menos que seja retornado.
6.  `()`, que significa “nada”. O ponto e vírgula transforma a última linha em uma instrução.

**Coloque as linhas em ordem.** `a` precisa existir antes do clone, e `b` precisa existir (e ser
`mut`) antes do `push`.

``` rust
fn main() {
    let a = String::from("hi");
    let mut b = a.clone();
    b.push('!');
    println!("{a} {b}");
}
```

**Saída**

``` text
hi hi!
```

<a id="answers-05-borrowing"></a>

## Capítulo 5: Referências e empréstimo

1.  `&` é um empréstimo somente de leitura, e pode haver vários. `&mut` permite mudar o valor, e só
    pode haver um de cada vez, sem nenhum `&` vivo ao mesmo tempo.
2.  A qualquer momento você pode ter muitos leitores (`&`) ou um só escritor (`&mut`), nunca os
    dois.
3.  `first` é um leitor, `push` é um escritor, e `first` é usado depois que o escritor começa. O
    `push` pode mover os dados, o que deixaria `first` apontando para memória liberada.
4.  `&str`, uma referência a um texto que vive dentro do programa.
5.  Um parâmetro `&str` aceita literais de string, fatias de strings e `String`s inteiras
    (emprestadas com `&`). Um parâmetro `&String` só aceita uma `String`.
6.  A `String` foi movida de `a` para `b`. Agora `b` é o dono, e `a` não é mais válida.
7.  `()`, porque o ponto e vírgula a transforma em uma instrução. Isso é um erro de tipo quando a
    função prometeu outra coisa.

**Coloque as linhas em ordem.** A função vem primeiro. Dentro de `main`, `text` precisa ser
declarado com `mut` antes de ser emprestado com `&mut`.

``` rust
fn add_world(s: &mut String) {
    s.push_str(" world");
}

fn main() {
    let mut text = String::from("hello");
    add_world(&mut text);
    println!("{text}");
}
```

**Saída**

``` text
hello world
```

<a id="answers-06-structs-and-methods"></a>

## Capítulo 6: Structs e métodos

1.  Um método tem `self` (de alguma forma) como primeiro parâmetro e é chamado com um ponto, como
    `r.area()`. Uma função associada não tem `self` e é chamada com `::`, como
    `Rectangle::new(3, 4)`.
2.  `&self` pega emprestado para ler, `&mut self` pega emprestado para mudar, e `self` toma a posse,
    então quem chamou não pode usar o valor depois.
3.  `#[derive(Debug)]`.
4.  Não. Ou a variável inteira é `mut`, ou não é.
5.  `grow` precisa de uma referência mutável, e isso exige `let mut big`. Um `let` simples deixa a
    variável somente para leitura.
6.  Ele é movido para dentro da função, e sua variável não pode mais ser usada, a menos que a struct
    seja `Copy` ou que a função a devolva.

**Coloque as linhas em ordem.** A struct vem primeiro, depois o `impl` dela, depois `main`.

``` rust
struct Counter {
    count: u32,
}

impl Counter {
    fn increment(&mut self) {
        self.count += 1;
    }
}

fn main() {
    let mut c = Counter { count: 0 };
    c.increment();
    println!("{}", c.count);
}
```

**Saída**

``` text
1
```

<a id="answers-07-enums-and-match"></a>

## Capítulo 7: Enums, Option e match

1.  Todo valor possível precisa de um braço, ou o código não compila. É útil porque, quando você
    acrescenta uma variante depois, o compilador mostra todos os `match` que precisam ser
    atualizados.
2.  `Some(5)` é uma caixa que guarda o número 5. `None` é uma caixa vazia. Os dois têm o tipo
    `Option<i32>`.
3.  São tipos diferentes. O `Option` pode estar vazio, e o Rust obriga você a decidir o que fazer
    nesse caso antes de poder usar o número que está dentro.
4.  Quando você só se importa com um padrão e quer ignorar o resto.
5.  “Qualquer outra coisa”. Ele combina com todo valor e não o liga a um nome.
6.  `&self` pega o valor emprestado para lê-lo. `&mut self` pega emprestado para mudá-lo.
7.  Uma, e nenhuma referência `&` pode estar viva ao mesmo tempo.

**Coloque as linhas em ordem.**

``` rust
enum Light { Red, Green }

fn name(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        _ => "go",
    }
}

fn main() {
    println!("{}", name(Light::Red));
    println!("{}", name(Light::Green));
}
```

**Saída**

``` text
stop
go
```

<a id="answers-08-collections"></a>

## Capítulo 8: Coleções: Vec, String e HashMap

1.  `v.get(i)` retorna um `Option`: `Some(&item)` ou `None`. `v[i]` retorna o item, ou entra em
    pânico se `i` estiver fora do intervalo.
2.  Um laço `for` sobre um `Vec` por valor o toma (um movimento). Escreva `for x in &v` para pegá-lo
    emprestado.
3.  O texto é UTF-8, e um caractere pode usar vários bytes, então um único índice não significaria
    um caractere. Use `.chars()`, ou um intervalo de bytes se tiver certeza.
4.  Soma um à contagem de `word`, começando do zero se a palavra for nova.
5.  Um `HashMap` não tem ordem fixa, então a saída poderia mudar de uma execução para outra.
6.  `Some(value)` e `None`.
7.  O `push` pode mover os itens para um bloco de memória maior, então a referência poderia apontar
    para memória liberada. O Rust faz valer, em tempo de compilação, a regra dos muitos leitores ou
    de um só escritor.

**Coloque as linhas em ordem.**

``` rust
fn main() {
    let mut passed = Vec::new();
    for s in [30, 80, 55, 10] {
        if s > 50 {
            passed.push(s);
        }
    }
    println!("{}", passed.len());
}
```

**Saída**

``` text
2
```

<a id="answers-09-errors"></a>

## Capítulo 9: Tratando erros

1.  Um pânico é para bugs e encerra o programa: um índice depois do fim de um `Vec`. Um `Result` é
    para falhas esperadas que quem chama deve tratar: converter um texto que não é um número.
2.  `Ok(T)` para sucesso e `Err(E)` para falha.
3.  Diante de um `Err`, ele retorna esse erro da função atual imediatamente. Diante de um `Ok`, ele
    entrega o valor de dentro e a função segue em frente.
4.  O `?` precisa de um lugar para onde retornar o erro. A `main` retorna `()` por padrão, que não
    pode guardar um erro. Mude-a para retornar um `Result`.
5.  Aceitável: em um teste, em um experimento rápido, ou em um literal que você sabe que é válido.
    Não aceitável: na entrada do usuário, no conteúdo de um arquivo ou em dados da rede.
6.  `Option` diz “um valor ou nada” (`Some` / `None`). `Result` diz “um valor ou um erro que explica
    o que deu errado” (`Ok` / `Err`).
7.  `None`. O método `get` retorna um `Option`, e não há nenhum item no índice 99.

**Coloque as linhas em ordem.**

``` rust
use std::num::ParseIntError;

fn double(text: &str) -> Result<i32, ParseIntError> {
    let n: i32 = text.parse()?;
    Ok(n * 2)
}

fn main() {
    println!("{:?}", double("21"));
}
```

**Saída**

``` text
Ok(42)
```

<a id="answers-10-traits-and-generics"></a>

## Capítulo 10: Traits e genéricos, com calma

1.  `T` representa qualquer tipo. `: PartialOrd` o restringe a tipos que podem ser comparados com
    `<` e `>`, e é isso que permite à função comparar dois deles.
2.  Uma lista nomeada de métodos que um tipo promete oferecer, para que se possa escrever código
    para “qualquer tipo que tenha estes”.
3.  `Debug` imprime uma forma pensada para quem programa (`{:?}`), e você pode derivá-lo. `Display`
    imprime a forma pensada para os usuários (`{}`), e você mesmo precisa escrevê-lo.
4.  A struct é copiada na atribuição e ao ser passada para funções, em vez de movida, então a
    variável antiga continua utilizável. Todos os campos dela também precisam ser `Copy`.
5.  Diz de quais entradas a referência retornada pega emprestado, para que o compilador possa
    conferir que o resultado não vive mais do que elas. Ele não muda por quanto tempo nada vive.
6.  Um enum genérico com duas variantes, `Some(T)` e `None`.
7.  Mover muda o dono e deixa a variável antiga inutilizável. Copiar duplica um valor pequeno, que
    vive só na pilha, e os dois continuam utilizáveis.

**Coloque as linhas em ordem.**

``` rust
trait Area {
    fn area(&self) -> u32;
}

struct Square(u32);

impl Area for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

fn main() {
    let s = Square(4);
    println!("{}", s.area());
}
```

**Saída**

``` text
16
```

<a id="answers-11-closures-and-iterators"></a>

## Capítulo 11: Closures e iteradores

1.  Uma closure com dois parâmetros, `a` e `b`, que retorna a soma deles.
2.  Uma closure captura as variáveis do lugar onde foi criada, em geral pegando-as emprestadas. Uma
    função não tem esse entorno.
3.  Métodos como `map` e `filter` só montam um plano. O trabalho acontece quando alguma coisa pede
    resultados, como `collect`, `sum` ou um laço `for`.
4.  `.iter()` pega cada `String` emprestada (`&String`) e deixa a lista em paz. `.into_iter()` tira
    cada `String` da lista e consome a lista.
5.  Ele precisa saber qual coleção construir. Diga a ele com uma anotação de tipo
    (`let v: Vec<i32> = ...`) ou com o turbofish (`.collect::<Vec<i32>>()`).
6.  Ele retorna esse erro da função atual imediatamente.
7.  Um `Option`: `Some(&item)` se o índice ou a chave existe, `None` se não existe.

**Coloque as linhas em ordem.**

``` rust
fn main() {
    let numbers = vec![1, 2, 3];
    let total: i32 = numbers
        .iter()
        .map(|n| n * n)
        .sum();
    println!("{total}");
}
```

**Saída**

``` text
14
```

<a id="answers-12-modules-crates-tests"></a>

## Capítulo 12: Módulos, crates e testes

1.  Um pacote é o que o Cargo compila: uma pasta com `Cargo.toml`. Um crate é um programa ou uma
    biblioteca dentro dele. Um módulo é um grupo de código com nome dentro de um crate.
2.  Privados. Coloque `pub` na frente de um item para torná-lo visível fora do módulo.
3.  Ele traz um nome para o escopo, para você poder usar um nome curto no lugar do caminho completo.
4.  `cargo add <nome>`.
5.  Ele marca código que só é compilado quando você executa os testes, para que os auxiliares de
    teste não acabem no seu programa normal.
6.  Uma condição sobre um tipo genérico, como `T: PartialOrd`, que diz o que o tipo precisa ser
    capaz de fazer.
7.  Ele executa o pipeline do iterador e reúne os itens em uma nova coleção, como um `Vec`.

**Coloque as linhas em ordem.**

``` rust
mod greet {
    pub fn hello() -> &'static str {
        "hello"
    }
}

use greet::hello;

fn main() {
    println!("{}", hello());
}
```

**Saída**

``` text
hello
```

<a id="answers-13-project-wordfreq"></a>

## Capítulo 13: Projeto: um contador de palavras

1.  Ela recebe um texto e retorna um valor, sem arquivos nem entrada, então um teste pode chamá-la
    com uma string pequena e comparar o resultado. A `main` lê arquivos e imprime, o que é mais
    difícil de conferir.
2.  Ela só lê o texto. Um `&str` pega emprestado, então quem chama continua com a posse e pode
    passar um literal, uma `String` ou uma fatia.
3.  Ele desempata. Se dois itens são iguais na contagem, `then` os compara pela palavra.
4.  Deu tudo certo, e não há valor para retornar. `Ok` é a variante de sucesso, e `()` quer dizer
    “nada”.
5.  `fs::read_to_string(path)?` retorna um `Err`, e `?` retorna esse erro de `main`, então o
    programa o imprime e termina com um código de falha.
6.  Ela pode usar o valor sem ser a dona dele. O dono continua com ele, e o empréstimo termina
    quando a função retorna.
7.  Não. `word` foi movida para o mapa, então agora o mapa é o dono dela. `String` não é `Copy`.
