# rust-playground

A place to learn Rust by building small things, one project per folder.

## The idea

Each numbered folder is a small, self-contained Cargo project that focuses on
one topic. The numbers give a rough learning order, from the basics to more
advanced work, so you can read the folders in order or jump to one topic.

Every project should:

- build and run with `cargo run` from inside its folder
- have its own `README.md` saying what it shows and how to try it
- keep comments that explain the Rust ideas being used, for someone still learning

## Projects

| # | Project | What it shows |
|---|---|---|
| 001 | [basic-api](001-basic-api/) | A JSON REST API with Axum: routes, JSON bodies, shared state and status codes. The Rust version of a FastAPI app. |

## Running a project

```sh
cd 001-basic-api
cargo run
```

## Adding a project

Cargo package names can't start with a digit, so give the folder its number and
the package a plain name:

```sh
cargo new 002-<topic> --name <topic> --vcs none
```

`--vcs none` stops Cargo from creating a separate git repo inside the folder.

## Why Rust?

Rust compiles to native code like C and C++, but the compiler checks memory
safety and data races before the program runs, through ownership and
borrowing rules. It does this without a garbage collector.

| | Rust | C / C++ | Go | Java / C# | Python / JavaScript |
|---|---|---|---|---|---|
| Runs as | Native binary | Native binary | Native binary | Bytecode on a VM (JVM / .NET) | Interpreter or JIT |
| Memory management | Ownership, checked when compiling | Manual | Garbage collector | Garbage collector | Garbage collector |
| Memory safety | Checked by the compiler (except in `unsafe` blocks) | Up to the programmer | Yes, at runtime | Yes, at runtime | Yes, at runtime |
| Null values | No null; `Option<T>` instead | Null pointers | `nil` | `null` | `None` / `null` / `undefined` |
| Typing | Static | Static | Static | Static | Dynamic (TypeScript adds static checks) |

## Benchmarks

The numbers below are copied from published sources, each one linked. Each
benchmark measures one kind of work on one machine, so treat them as a guide
rather than a final ranking.

### The Computer Language Benchmarks Game

Elapsed seconds for the fastest program in each language (lower is better;
the fastest in each row is in bold).

| Benchmark | Rust | C++ | C# | Java | Go | Node.js | Python 3 |
|---|---|---|---|---|---|---|---|
| n-body | 2.19 | **2.15** | 3.20 | 6.92 | 6.39 | 8.55 | 372.41 |
| spectral-norm | **0.72** | **0.72** | 0.96 | 1.61 | 1.43 | 1.60 | 90.37 |
| fannkuch-redux | 3.81 | 3.33 | **2.35** | 10.48 | 8.36 | 11.07 | 311.18 |
| mandelbrot | 0.95 | **0.89** | 3.23 | 4.16 | 3.77 | 4.05 | 182.94 |
| binary-trees | 1.07 | **1.01** | 6.40 | 2.62 | 14.21 | 8.61 | 33.37 |
| fasta | **0.78** | **0.78** | 1.23 | 1.20 | 1.27 | 2.56 | 27.95 |

- **What it shows:** Rust and C++ are close on every test, and both are
  usually ahead of the languages that use a garbage collector. They are not
  always ahead: C# has the fastest fannkuch-redux. CPython is about 30 to
  190 times slower than Rust on this CPU-heavy work.
- **Caveat:** many of the fastest programs, in several languages, use
  hand-written SIMD or `unsafe` code. They show what is possible, not what
  typical code gets.
- **Setup:** quad-core 3.0 GHz Intel i5-3330 with Ubuntu 24.04, measured in
  early 2025 (site release 25.03). Versions: Rust 1.84.1, g++ 14.2.0,
  .NET 9.0, Java 23, Go 1.23.1, Node.js 23.8.0, Python 3.13.0.
- **Sources:** [Rust vs Go](https://benchmarksgame-team.pages.debian.net/benchmarksgame/fastest/rust-go.html),
  [Rust vs C++](https://benchmarksgame-team.pages.debian.net/benchmarksgame/fastest/rust-gpp.html),
  [Rust vs Node.js](https://benchmarksgame-team.pages.debian.net/benchmarksgame/fastest/node-rust.html),
  [Python 3 vs Go](https://benchmarksgame-team.pages.debian.net/benchmarksgame/fastest/python3-go.html),
  [Java vs Go](https://benchmarksgame-team.pages.debian.net/benchmarksgame/fastest/javavm-go.html),
  [C# vs Go](https://benchmarksgame-team.pages.debian.net/benchmarksgame/fastest/csharpcore-go.html),
  [machine details](https://benchmarksgame-team.pages.debian.net/benchmarksgame/how-programs-are-measured.html).

### Energy, time and memory (peer-reviewed study)

From Table 4 of *Energy Efficiency across Programming Languages: How Do
Energy, Time, and Memory Relate?* by Pereira et al., SLE '17 (ACM SIGPLAN
International Conference on Software Language Engineering, 2017),
[doi:10.1145/3136014.3136031](https://doi.org/10.1145/3136014.3136031).
Each value is normalized so that the best language in that column is 1.00
(lower is better). The study ran 10 Benchmarks Game problems in 27 languages.

| Language | Energy | Time | Memory |
|---|---|---|---|
| C | 1.00 | 1.00 | 1.17 |
| **Rust** | **1.03** | **1.04** | **1.54** |
| C++ | 1.34 | 1.56 | 1.34 |
| Java | 1.98 | 1.89 | 6.01 |
| C# | 3.14 | 3.14 | 2.85 |
| Go | 3.23 | 2.83 | 1.05 |
| JavaScript | 4.45 | 6.52 | 4.59 |
| TypeScript | 21.50 | 46.20 | 4.69 |
| PHP | 29.30 | 27.64 | 2.57 |
| Ruby | 69.91 | 59.34 | 3.97 |
| Python | 75.88 | 71.90 | 2.80 |

The 1.00 for memory belongs to Pascal, which isn't shown. These figures are
from 2017; all these languages have newer versions since.

### Memory safety in production: Android

Google's Android team reported these figures in
[*Rust in Android: move fast and fix things*](https://blog.google/security/rust-in-android-move-fast-fix-things/)
(Jeff Vander Stoep, 13 November 2025):

- **About 1000x fewer memory-safety vulnerabilities per line than C/C++:** an
  estimated 0.2 per million lines of Rust, against a historical figure close
  to 1,000 per million lines for Android's C and C++. The Rust estimate comes
  from about 5 million lines and one near-miss vulnerability.
- **About 4x lower rollback rate:** for medium and large changes, Rust
  changes are rolled back about 4x less often than C++ changes.
- **Less review work:** Rust changes spend about 25% less time in code review
  and need about 20% fewer revisions than C++ changes of a similar size.

### Web frameworks

The benchmarks above test CPU-heavy work. A typical web API spends much of
its time waiting on the network and the database, so the gap between
languages there is usually smaller. For web servers specifically, see the
[TechEmpower Web Framework Benchmarks](https://www.techempower.com/benchmarks/),
which test Axum, Actix, FastAPI, Express, Gin, Spring, ASP.NET Core and many
other frameworks on the same hardware.
