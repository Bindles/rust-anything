---
title: PHP (preview)
description: PHP is in preview. analyze plans a PHP app, and a PHP CLI or server can be recorded, replayed and put behind a Rust front door.
---

# PHP (preview)

| | |
| --- | --- |
| Unit | a folder of functions and `public static` methods |
| Bridge | a JSON dispatcher over `ext-ffi` |
| Today | whole apps: `app record`, `app replay` and the front door, for CLIs and servers (`php -S`) |
| Status | Verified on PEAR `XML_Util` 1.4.5 behind a facade: 1,838/1,838, gate passes; no `shadow`, no `--batch`, no `profile` |

`analyze` plans a PHP app: Composer packages and PSR-4 autoloading, risks such as loose comparison and integer overflow into floats, and Composer packages mapped to crates. Types come from PHP types and phpdoc.

A PHP CLI or server can be recorded, replayed and put behind a Rust front door:

```sh
rust-anything app record . -- php cli.php
rust-anything app record . --http -- php -S 127.0.0.1:{port} router.php
rust-anything app replay .
rust-anything app front-door .
```

Top-level functions with scalar, string, list and assoc-array parameters bridge through PHP's FFI; static methods, classes, objects, references, variadics, callables and generators stay in PHP with the reason.

CI installs PHP only on macOS, so the PHP tests run in CI there and skip on Linux and Windows.
