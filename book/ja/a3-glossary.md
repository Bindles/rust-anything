<!-- i18n: source=d013b583 status=draft -->

# 用語集

<div class="lede">

本書に出てくる言葉の短い定義を、英語の用語のアルファベット順に並べました。数字は、さらに詳しく読める章を示します。

</div>

| 用語                                | 意味                                                                                           | 章                                                              |
|-------------------------------------|------------------------------------------------------------------------------------------------|-----------------------------------------------------------------|
| **アーム（Arm）**                   | `match`の1行分：パターン、`=>`、そして式。                                                     | [7](07-enums-and-match.md)                                      |
| **配列（Array）**                   | 同じ型の値を、決まった個数だけ並べたリスト：`[1, 2, 3]`。                                      | [2](02-values-and-variables.md)                                 |
| **関連関数（Associated function）** | `impl`ブロックの中にある、`self`を持たない関数。`String::from`のように`::`で呼び出します。     | [6](06-structs-and-methods.md)                                  |
| **借用（Borrow）**                  | 値を所有せずに、参照を通して使うこと。                                                         | [5](05-borrowing.md)                                            |
| **Cargo**                           | Rustのビルドツール、パッケージマネージャー、テストランナー。                                   | [1](01-hello-cargo.md)                                          |
| **クローン（Clone）**               | `.clone()`で、値の完全で独立したコピーを作ること。                                             | [4](04-ownership.md)                                            |
| **クロージャ（Closure）**           | `\|x\| x + 1`のように書く、名前のない小さな関数。まわりにある変数を使えます。                    | [11](11-closures-and-iterators.md)                              |
| **コンパイラ（Compiler）**          | コードを検査して、プログラムに変えるプログラム（`rustc`）。                                    | [1](01-hello-cargo.md)                                          |
| **コピー（Copy）**                  | 整数のように、ムーブではなくコピーされる型。                                                   | [4](04-ownership.md)                                            |
| **クレート（Crate）**               | コンパイルの単位。1つのプログラム、または1つのライブラリ。                                     | [12](12-modules-crates-tests.md)                                |
| **導出（Derive）**                  | `#[derive(...)]`：よく使うトレイトをコンパイラに書いてもらうこと。                             | [6](06-structs-and-methods.md), [10](10-traits-and-generics.md) |
| **ドロップ（Drop）**                | 所有者がスコープを抜けたときに、値を解放すること。                                             | [4](04-ownership.md)                                            |
| **列挙型（Enum）**                  | 複数のバリアントのうちの1つである型。                                                          | [7](07-enums-and-match.md)                                      |
| **式（Expression）**                | `a + b`のように、値を求めるコード。                                                            | [3](03-functions-and-control-flow.md)                           |
| **ジェネリクス（Generic）**         | `T`のような型パラメータを使って、多くの型に対して動くコード。                                  | [10](10-traits-and-generics.md)                                 |
| **ヒープ（Heap）**                  | 大きさが前もってわからないデータのためのメモリ領域。                                           | [4](04-ownership.md)                                            |
| **不変（Immutable）**               | 変更できないこと。`mut`を付けない限り、変数は不変です。                                        | [2](02-values-and-variables.md)                                 |
| **イテレータ（Iterator）**          | 要素を1つずつ渡してくれるもの。                                                                | [11](11-closures-and-iterators.md)                              |
| **ライフタイム（Lifetime）**        | 参照が有効であり続ける期間。`'a`のようなラベルが、関数に入る参照と、出ていく参照をつなぎます。 | [10](10-traits-and-generics.md)                                 |
| **マクロ（Macro）**                 | コードを書くコード。関数のように使うマクロは、`println!`のように`!`で終わります。              | [1](01-hello-cargo.md)                                          |
| **メソッド（Method）**              | 型に属し、ドットを付けて呼び出す関数。                                                         | [6](06-structs-and-methods.md)                                  |
| **モジュール（Module）**            | クレートの中で、名前を付けたコードのまとまり。                                                 | [12](12-modules-crates-tests.md)                                |
| **ムーブ（Move）**                  | 所有権を、ある変数から別の変数へ渡すこと。古い変数は使えなくなります。                         | [4](04-ownership.md)                                            |
| **可変（Mutable）**                 | 変更できること。`mut`で示します。                                                              | [2](02-values-and-variables.md)                                 |
| **Option**                          | `Some(value)`か`None`のどちらかである列挙型。Rustでの`null`の代わりです。                      | [7](07-enums-and-match.md)                                      |
| **所有者（Owner）**                 | 値と、その値をドロップする責任を持つ、ただ1つの変数。                                          | [4](04-ownership.md)                                            |
| **パッケージ（Package）**           | `cargo new`が作るもの。`Cargo.toml`のあるフォルダー。                                          | [12](12-modules-crates-tests.md)                                |
| **パニック（Panic）**               | プログラムを止めるクラッシュ。バグのときに使います。                                           | [8](08-collections.md), [9](09-errors.md)                       |
| **パターン（Pattern）**             | `match`、`if let`、`let`の中で、値と見比べる形。                                               | [7](07-enums-and-match.md)                                      |
| **参照（Reference）**               | 値を所有せずに、そこへたどり着くためのアドレス。`&x`と書きます。                               | [5](05-borrowing.md)                                            |
| **Result**                          | `Ok(value)`か`Err(error)`のどちらかである列挙型。                                              | [9](09-errors.md)                                               |
| **スコープ（Scope）**               | 変数が存在するコードの範囲で、閉じる`}`までです。                                              | [4](04-ownership.md)                                            |
| **シャドーイング（Shadowing）**     | 古い変数と同じ名前で、新しい変数を作ること。                                                   | [2](02-values-and-variables.md)                                 |
| **スライス（Slice）**               | リストやテキストの一部への参照：`&s[0..3]`。                                                   | [5](05-borrowing.md)                                            |
| **スタック（Stack）**               | 大きさが決まったデータと関数呼び出しのための、高速なメモリ領域。                               | [4](04-ownership.md)                                            |
| **文（Statement）**                 | `let x = 5;`のように、何かをして、値は返さないコード。                                         | [3](03-functions-and-control-flow.md)                           |
| **String**                          | 自分で所有する、大きくできるテキスト。                                                         | [8](08-collections.md)                                          |
| **`&str`**                          | 借りたテキストの一部。文字列リテラルは、この型を持ちます。                                     | [5](05-borrowing.md)                                            |
| **構造体（Struct）**                | 名前付きのフィールドをまとめる型。                                                             | [6](06-structs-and-methods.md)                                  |
| **トレイト（Trait）**               | 型が持つと約束するメソッドの集まり。                                                           | [10](10-traits-and-generics.md)                                 |
| **トレイト境界（Trait bound）**     | `T: PartialOrd`のように、ジェネリックな型に付ける条件。                                        | [10](10-traits-and-generics.md)                                 |
| **タプル（Tuple）**                 | 異なる型でもよい値を、決まった個数だけまとめたもの。                                           | [2](02-values-and-variables.md)                                 |
| **型推論（Type inference）**        | コンパイラが、型を代わりに割り出すこと。                                                       | [2](02-values-and-variables.md)                                 |
| **バリアント（Variant）**           | 列挙型の選択肢の1つ。                                                                          | [7](07-enums-and-match.md)                                      |
| **Vec**                             | ヒープにある、大きくできるリスト。                                                             | [8](08-collections.md)                                          |
