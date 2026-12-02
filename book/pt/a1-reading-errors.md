<!-- i18n: source=b9eac050 status=draft -->

# Guia de campo dos erros do compilador

<div class="lede">

Você vai ver erros do compilador todos os dias, e eles são o professor mais rápido que o Rust tem.
Esta página mostra como ler um erro e lista os erros que os iniciantes mais encontram, em linguagem
simples, com a correção de sempre.

</div>

## Cinco passos para qualquer erro

1.  **Leia o título.** É a primeira linha, que começa com `error[E....]`. O código entre colchetes,
    como `E0382`, é o nome do erro. Você pode pesquisá-lo ou executar `rustc --explain E0382` para
    ver uma explicação longa, com exemplos.
2.  **Encontre o lugar.** A linha que começa com `-->` informa o arquivo, a linha e a coluna.
3.  **Leia as marcas sob o código.** O Rust desenha marcas (`^^^` e `---`) com notas curtas. Juntas,
    elas contam uma história: onde algo começou, onde mudou, onde foi usado.
4.  **Procure `help:` e `note:`.** Muitas vezes a correção já vem escrita para você. Leia antes de
    copiar. É uma sugestão, e às vezes não é o melhor design.
5.  **Corrija o primeiro erro e execute de novo.** Os erros seguintes costumam ser causados pelo
    primeiro. Corrigi-lo pode eliminar outros cinco.

Execute `cargo check` depois de cada pequena mudança. É a maneira mais rápida de perguntar ao
compilador o que ele acha.

## Os erros que você mais vai encontrar

| Código  | Título, em linguagem simples                                                        | A correção de sempre                                                                                                          | Capítulo                                                               |
|---------|-------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------|
| `E0382` | Você usou um valor depois de movê-lo.                                               | Pegue-o emprestado (`&x`) em vez de movê-lo, ou use `.clone()` se você realmente precisa de uma segunda cópia.                | [4](04-ownership.md)                                                   |
| `E0502` | Você tentou mudar algo enquanto ele está sendo lido.                                | Termine de usar o leitor primeiro, ou reordene as linhas.                                                                     | [5](05-borrowing.md)                                                   |
| `E0499` | Dois `&mut` para a mesma coisa ao mesmo tempo.                                      | Use um de cada vez. Termine o primeiro antes de começar o segundo.                                                            | [5](05-borrowing.md)                                                   |
| `E0596` | Você tentou mudar algo por uma referência `&`, ou por uma variável que não é `mut`. | Escreva `let mut x`, ou receba `&mut` na assinatura e passe `&mut x`.                                                         | [2](02-values-and-variables.md), [5](05-borrowing.md)                  |
| `E0384` | Você atribuiu um valor a uma variável que não é `mut`.                              | Escreva `let mut x`.                                                                                                          | [2](02-values-and-variables.md)                                        |
| `E0308` | Tipos incompatíveis: era esperado um tipo e foi encontrado outro.                   | Converta (`as`, `.to_string()`, `.parse()`) ou corrija o tipo. Confira se não sobrou um ponto e vírgula no fim de uma função. | [2](02-values-and-variables.md), [3](03-functions-and-control-flow.md) |
| `E0597` | Uma referência dura mais do que aquilo para o que aponta.                           | Mantenha o dono vivo por mais tempo, ou retorne um valor que tenha dono.                                                      | [5](05-borrowing.md)                                                   |
| `E0004` | Um `match` não cobre todos os casos.                                                | Acrescente o braço que falta, ou `_ =>`.                                                                                      | [7](07-enums-and-match.md)                                             |
| `E0277` | Um tipo não tem a capacidade de que o código precisa (falta um trait).              | Acrescente a restrição, use `derive` no trait ou use outro tipo. Para o `?`: retorne um `Result`.                             | [9](09-errors.md), [10](10-traits-and-generics.md)                     |
| `E0106` | Falta o especificador de tempo de vida.                                             | Acrescente o `'a` que o compilador sugere.                                                                                    | [10](10-traits-and-generics.md)                                        |
| `E0603` | Você usou algo privado.                                                             | Acrescente `pub` a ele.                                                                                                       | [12](12-modules-crates-tests.md)                                       |

Mais quatro aparecem com frequência, e todos têm causas simples. Aqui estão eles, com o código que
causa cada um.

### E0425: cannot find value

Um nome escrito errado. O compilador até adivinha o que você quis dizer.

**src/main.rs**

``` rust
fn main() {
    let total = 5;
    println!("{}", totl);
}
```

**O que o compilador diz**

``` text
error[E0425]: cannot find value `totl` in this scope
 --> src/main.rs:3:20
  |
3 |     println!("{}", totl);
  |                    ^^^^
  |
help: a local variable with a similar name exists
  |
3 |     println!("{}", total);
```

### E0599: no method named …

Você chamou um método que o tipo não tem. Confira a grafia e procure na documentação o que o tipo
oferece. Os inteiros têm `abs` e `pow`, por exemplo, mas não `length`.

**src/main.rs**

``` rust
fn main() {
    let n = 5;
    println!("{}", n.length());
}
```

**O que o compilador diz**

``` text
error[E0599]: no method named `length` found for type `{integer}` in the current scope
 --> src/main.rs:3:22
  |
3 |     println!("{}", n.length());
  |                      ^^^^^^ method not found in `{integer}`
```

### E0433: use of undeclared type

Você usou um nome que não foi importado. Acrescente a linha `use` que o compilador sugere.

**src/main.rs**

``` rust
fn main() {
    let mut m = HashMap::new();
    m.insert(1, 2);
}
```

**O que o compilador diz**

``` text
error[E0433]: cannot find type `HashMap` in this scope
 --> src/main.rs:2:17
  |
2 |     let mut m = HashMap::new();
  |                 ^^^^^^^ use of undeclared type `HashMap`
  |
help: consider importing this struct
  |
1 + use std::collections::HashMap;
```

### E0282: type annotations needed

O Rust não conseguiu descobrir um tipo a partir do código. Diga a ele qual é, com uma anotação de
tipo ou com o turbofish.

**src/main.rs**

``` rust
fn main() {
    let items = Vec::new();
    println!("{}", items.len());
}
```

**O que o compilador diz**

``` text
error[E0282]: type annotations needed for `Vec<_>`
 --> src/main.rs:2:9
  |
2 |     let items = Vec::new();
  |         ^^^^^   ---------- type must be known at this point
```

Neste programa a lista nunca recebe um item, então o Rust não tem como saber o tipo dela. Escreva
`let items: Vec<i32> = Vec::new();` ou acrescente um item.

## Alguns hábitos que economizam tempo

- **Não lute contra o compilador por tentativa e erro.** Pergunte sobre qual ideia o erro trata.
  Quase todos são um destes: *uso depois de mover* ([capítulo 4](04-ownership.md)), *emprestado duas
  vezes* ou *emprestado enquanto muda* ([capítulo 5](05-borrowing.md)).
- **Desenhe.** Escreva as variáveis como caixas e desenhe uma seta para cada referência. A figura do
  [capítulo 4](04-ownership.md) explica a maioria dos erros.
- **Deixe o exemplo menor.** Apague código até que o erro seja a única coisa que sobrou. O formato
  do problema fica claro, e é a melhor maneira de pedir ajuda.
- **Confie na linha `help:`, mas confira.** Acrescentar `.clone()` ou `mut` onde o compilador manda
  muitas vezes está certo e às vezes esconde um problema de design.
- **Leia o erro de novo amanhã.** Um erro que não fazia sentido na segunda-feira muitas vezes parece
  português claro na sexta.
