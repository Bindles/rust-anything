---
title: C# (preview)
description: C# is in preview. analyze reads .csproj projects, and a C# CLI or ASP.NET server can be recorded, replayed and put behind a Rust front door.
---

# C# (preview)

| | |
| --- | --- |
| Unit | a folder of `public static` methods |
| Bridge | a JSON dispatcher over P/Invoke |
| Today | whole apps: `app record`, `app replay` and the front door, for CLIs and ASP.NET servers (`dotnet <app>.dll`) |
| Status | Verified on Google.Protobuf 3.29.0's `CodedOutputStream.ComputeSize.cs`: 2,941/2,941 with 2 lone-surrogate cases in `known-diffs.jsonl`, gate passes; no `shadow`, no `--batch` |

`analyze` reads `.csproj` projects and their NuGet packages (mapped to crates), resolves `using` directives to folders, and flags what C# does differently: `decimal`, `dynamic`, LINQ's deferred queries, `Task`, `lock`, reflection.

Record a built app:

```sh
rust-anything app record . -- dotnet out/app.dll
rust-anything app record . --http -- dotnet out/app.dll --urls http://127.0.0.1:{port}
rust-anything app replay .
rust-anything app front-door .
```

Public static methods bridge through P/Invoke; the ones that cannot cross stay in C# with the reason.

CI installs .NET only on macOS, so the C# tests run in CI there and skip on Linux and Windows. Kotlin, PowerShell and Swift have their own pages; open an issue (or upvote one) for a language that is missing.
