<!-- i18n: source=768e7a61 status=draft -->

# Guia de consulta rápida

<div class="lede">

Tudo o que está no livro, em poucas páginas. Use para consultar alguma coisa. Ele não substitui os
capítulos.

</div>

## Variáveis e tipos

| Você quer                                          | Você escreve                                             |
|----------------------------------------------------|----------------------------------------------------------|
| Uma variável fixa                                  | `let x = 5;`                                             |
| Uma variável que pode mudar                        | `let mut x = 5;`                                         |
| Uma constante                                      | `const MAX: u32 = 100;`                                  |
| Uma nova variável, com o mesmo nome (sombreamento) | `let x = x + 1;`                                         |
| Um tipo explícito                                  | `let x: i64 = 5;`                                        |
| Converter entre números                            | `x as f64`                                               |
| Inteiros                                           | `i8 i16 i32 i64 i128 isize`, `u8 u16 u32 u64 u128 usize` |
| Números de ponto flutuante                         | `f32 f64`                                                |
| Outros                                             | `bool`, `char` (`'a'`), `&str` (`"text"`), `String`      |
| Uma tupla e suas partes                            | `let t = (1, "a");` `t.0` `t.1`                          |
| Um array de três itens, cinco zeros                | `[1, 2, 3]`, `[0; 5]`                                    |

## Funções e controle de fluxo

| Você quer                         | Você escreve                                           |
|-----------------------------------|--------------------------------------------------------|
| Uma função                        | `fn add(a: i32, b: i32) -> i32 { a + b }`              |
| Retornar antes do fim             | `return x;`                                            |
| If / else                         | `if a > b { ... } else if a == b { ... } else { ... }` |
| If como valor                     | `let v = if ok { 1 } else { 2 };`                      |
| Repetir para sempre, com um valor | `let r = loop { break 5; };`                           |
| While                             | `while n > 0 { n -= 1; }`                              |
| For sobre um intervalo            | `for i in 0..5 { }`, `for i in 0..=5 { }`              |
| For sobre uma lista               | `for x in &list { }`, `for x in &mut list { }`         |
| Em ordem inversa                  | `for i in (0..5).rev() { }`                            |
| Um comentário                     | `// text`                                              |

## Posse e empréstimo

| Regra                    | Em palavras                                                           |
|--------------------------|-----------------------------------------------------------------------|
| Dono                     | Cada valor tem exatamente um dono.                                    |
| Movimento                | Atribuir ou passar um valor que tem dono o move. O nome antigo morre. |
| Descarte                 | Quando o dono sai do escopo, o valor é descartado.                    |
| Cópia                    | Números, `bool`, `char` e tuplas deles são copiados, não movidos.     |
| Clone                    | `x.clone()` faz uma cópia de verdade, quando você pede.               |
| Empréstimo compartilhado | `&x`. Vários são permitidos. Só leitura.                              |
| Empréstimo mutável       | `&mut x`. Só um, e nenhum `&` ao lado.                                |
| Um empréstimo dura       | Do ponto onde é feito até o último uso.                               |
| Nada solto               | Uma referência não pode durar mais do que o valor para o qual aponta. |

| Parâmetro        | Significado                                             |
|------------------|---------------------------------------------------------|
| `s: String`      | Toma a posse.                                           |
| `s: &str`        | Olha o texto. Prefira este para o texto que você só lê. |
| `s: &mut String` | Pega emprestado para mudar.                             |
| `xs: &[i32]`     | Olha uma lista ou um array.                             |

## Structs, enums e match

| Você quer               | Você escreve                                                            |
|-------------------------|-------------------------------------------------------------------------|
| Uma struct              | `struct P { x: i32, y: i32 }`                                           |
| Criar uma               | `let p = P { x: 1, y: 2 };`                                             |
| Um método               | `impl P { fn len(&self) -> i32 { self.x } }`                            |
| Uma função associada    | `impl P { fn new() -> P { P { x: 0, y: 0 } } }`, chamada com `P::new()` |
| Imprimir para depuração | `#[derive(Debug)]`, depois `{:?}` ou `{:#?}`                            |
| Um enum                 | `enum Shape { Circle(f64), Rect { w: f64, h: f64 }, Empty }`            |
| Match                   | `match v { Shape::Empty => 0.0, Shape::Circle(r) => r, _ => 1.0 }`      |
| Padrões do match        | `1 \| 2`, `3..=9`, `x if x > 5`, `_`                                     |
| Um caso só              | `if let Some(x) = opt { }`                                              |

## Option e Result

| Você tem                                          | Você escreve                                             |
|---------------------------------------------------|----------------------------------------------------------|
| Um valor que pode estar ausente                   | `Option<T>`: `Some(x)` ou `None`                         |
| Um padrão se estiver ausente                      | `opt.unwrap_or(0)`                                       |
| Um resultado que pode falhar                      | `Result<T, E>`: `Ok(x)` ou `Err(e)`                      |
| Repassar o erro para cima                         | `let x = thing()?;` (a função precisa retornar `Result`) |
| Converter texto                                   | `"42".parse::<i32>()`                                    |
| Option para Result                                | `opt.ok_or("missing")`                                   |
| Derrubar o programa (só em testes e experimentos) | `.unwrap()`, `.expect("why")`                            |
| Uma `main` que pode falhar                        | `fn main() -> Result<(), Box<dyn std::error::Error>>`    |

## Coleções

| Você quer               | Você escreve                                                                 |
|-------------------------|------------------------------------------------------------------------------|
| Uma lista               | `let mut v = vec![1, 2, 3]; v.push(4);`                                      |
| Acesso seguro a um item | `v.get(i)` retorna `Option<&T>`                                              |
| Tamanho, último item    | `v.len()`, `v.pop()`                                                         |
| Texto                   | `let mut s = String::from("hi"); s.push_str("!");`                           |
| Montar texto            | `format!("{a}-{b}")`                                                         |
| Caracteres de um texto  | `s.chars()` (nunca `s[0]`)                                                   |
| Um mapa                 | `use std::collections::HashMap; let mut m = HashMap::new(); m.insert(k, v);` |
| Buscar                  | `m.get(&k)` retorna `Option<&V>`                                             |
| Contar com um mapa      | `*m.entry(k).or_insert(0) += 1;`                                             |
| Ordenar                 | `v.sort()`, `v.sort_by_key(\|x\| x.len())`                                     |

## Iteradores e closures

| Você quer                                                     | Você escreve                                                           |
|---------------------------------------------------------------|------------------------------------------------------------------------|
| Uma closure                                                   | `\|x\| x * 2`                                                            |
| Percorrer por empréstimo / por empréstimo mutável / por valor | `.iter()` / `.iter_mut()` / `.into_iter()`                             |
| Transformar                                                   | `.map(\|x\| x * 2)`                                                      |
| Manter alguns                                                 | `.filter(\|x\| **x > 3)` (em `.iter()`, uma referência a uma referência) |
| Juntar                                                        | `.collect::<Vec<_>>()`                                                 |
| Somar, contar                                                 | `.sum::<i32>()`, `.count()`                                            |
| O primeiro que combina                                        | `.find(\|x\| ...)` retorna `Option`                                      |
| Algum / todos                                                 | `.any(\|x\| ...)`, `.all(\|x\| ...)`                                       |
| Posição e item                                                | `.enumerate()`                                                         |
| Duas listas juntas                                            | `a.iter().zip(b.iter())`                                               |

## Traits e genéricos

| Você quer                     | Você escreve                                               |
|-------------------------------|------------------------------------------------------------|
| Uma função genérica           | `fn largest<T: PartialOrd>(xs: &[T]) -> &T`                |
| Um trait                      | `trait Speak { fn speak(&self) -> String; }`               |
| Implementá-lo                 | `impl Speak for Dog { fn speak(&self) -> String { ... } }` |
| Aceitar qualquer tipo assim   | `fn f(x: &impl Speak)` ou `fn f<T: Speak>(x: &T)`          |
| Traits comuns com derive      | `#[derive(Debug, Clone, Copy, PartialEq)]`                 |
| Impressão para o usuário      | `impl std::fmt::Display for T { ... }`                     |
| Uma etiqueta de tempo de vida | `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`        |

## Impressão

| Formato                             | Imprime                                             |
|-------------------------------------|-----------------------------------------------------|
| `{}`                                | Texto simples (precisa de `Display`)                |
| `{:?}` / `{:#?}`                    | Forma de depuração / espalhada em várias linhas     |
| `{x}`                               | A variável `x`, escrita no próprio texto            |
| `{:.2}`                             | Duas casas decimais                                 |
| `{:>6}` `{:<6}` `{:^6}`             | À direita, à esquerda, centralizado em seis colunas |
| `{:04}`                             | Preenchido com zeros até quatro dígitos             |
| `println!` / `print!` / `eprintln!` | Com quebra de linha / sem / para o erro padrão      |

## Módulos e Cargo

| Você quer                             | Você escreve ou executa                        |
|---------------------------------------|------------------------------------------------|
| Um módulo                             | `mod garden { pub fn plant() {} }`             |
| Um módulo em um arquivo               | `mod garden;` e o código em `src/garden.rs`    |
| Nomes mais curtos                     | `use garden::plant;`                           |
| Um novo projeto                       | `cargo new name`                               |
| Verificar rápido / executar / testar  | `cargo check` / `cargo run` / `cargo test`     |
| Passar argumentos para o seu programa | `cargo run -- arg1 arg2`                       |
| Compilação de release                 | `cargo build --release`                        |
| Adicionar uma biblioteca              | `cargo add name`                               |
| Formatar / linter                     | `cargo fmt` / `cargo clippy`                   |
| Explicar um erro                      | `rustc --explain E0382`                        |
| Um teste                              | `#[test] fn works() { assert_eq!(1 + 1, 2); }` |
