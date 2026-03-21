# Autarky

**A statically typed, functional programming language built on Linear Logic — where the compiler mathematically guarantees memory safety, with no Garbage Collector and no manual memory management.**

> *Internal codename: Project Ouroboros*

---

## Overview

Autarky is a systems programming language that treats every variable as a physical resource. The compiler enforces a strict rule: **every bound variable must be consumed exactly once.** This single constraint eliminates entire classes of bugs — memory leaks, use-after-free errors, and data races — at compile time, before your code ever runs.

Unlike languages that rely on a Garbage Collector (Go, Java, Python) or manual allocation (C, C++), Autarky proves memory safety through *Linear Type Theory*. Once the proof is complete, all type metadata is stripped from the output, leaving lean, deterministic bytecode with zero runtime overhead.

Autarky v1.0.0 is **self-hosting**: the compiler can compile its own source code.

---

## Core Principles

| Principle | Description |
|---|---|
| **Linear Types** | Every variable is consumed exactly once. Unused variables and double-uses are compile-time errors. |
| **No Garbage Collector** | Memory lifetimes are proven at compile time. There are no runtime GC pauses; execution is fully deterministic. |
| **Proof Erasure** | The compiler verifies safety, then discards all type metadata. The resulting bytecode carries zero overhead from the type system. |
| **Self-Hosting** | The Autarky compiler can compile its own source. This is the primary maturity benchmark for any language implementation. |

---

## Quick Start

**Prerequisites:** [Rust](https://www.rust-lang.org/) (stable toolchain)

```bash
# Clone the repository
git clone https://github.com/yourusername/autarky.git
cd autarky

# Build the compiler
cargo build --release

# Run an Autarky program through the built-in VM
cargo run --release -- --file examples/01_tuple_math.aut
```

**Expected output for a passing program:**

```
✅ Type Check Passed
✅ Proof Erasure Complete
🚀 Executing...
```

---

## Language at a Glance

Autarky programs are composed of lambda functions. The compiler tracks every variable through its entire lifetime.

### Functions

```autarky
// A function that takes an Int and adds 10.
// x is used exactly once — the compiler accepts this.
\x : Int .
  x + 10
```

### Pairs (Tuples)

```autarky
// Unpack a pair and swap its elements.
\p : Pair Int Int .
  unpack p into a, b in
    mkpair b a
```

### Branching (Sum Types)

```autarky
// Both branches must consume the same set of outer variables.
\coin_flip : Either Int Int .
  match coin_flip with
    Left  heads_val => heads_val + 100
  | Right tails_val => tails_val - 50
```

### Closures

```autarky
// The inner function captures y. Ownership transfers to the closure.
\y : Int .
  (\x : Int . x + y)
```

See [`docs/tutorial.md`](docs/tutorial.md) for a full introduction and [`docs/cheatsheet.md`](docs/cheatsheet.md) for a syntax reference.

---

## Compiler Errors

The Autarky type checker enforces linearity and will refuse to compile programs that violate it.

| Error | Cause |
|---|---|
| `Variable Leaked` | A bound variable was never used before the function returned. |
| `Unbound Variable` | A variable was used after it had already been consumed, or it was never bound. |
| `Branch Mismatch` | A `match` expression consumed different sets of outer variables across its branches. |

---

## Documentation

| Document | Purpose |
|---|---|
| [`docs/tutorial.md`](docs/tutorial.md) | Step-by-step introduction to linear programming in Autarky |
| [`docs/cheatsheet.md`](docs/cheatsheet.md) | Quick-reference syntax guide |
| [`docs/faq.md`](docs/faq.md) | Answers to common questions about Linear Logic and the compiler |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | Architecture overview and contributor guide |
| [`WHITEPAPER.md`](WHITEPAPER.md) | Technical design and development history |
| [`LANGUAGE.md`](LANGUAGE.md) | Terminology, naming conventions, and style guide |

---

## Roadmap

Autarky currently targets a custom stack-based Virtual Machine. The next major milestone is a **native LLVM backend**.

### LLVM Backend (Active)

Because Autarky's IR is already in a simplified, memory-safe form after Proof Erasure, its nodes map cleanly onto LLVM's Static Single Assignment (SSA) form. The planned integration uses the [`inkwell`](https://github.com/TheDan64/inkwell) crate to produce native `x86_64` and `ARM64` binaries from the existing IR.

**To contribute:** See the LLVM section in [`CONTRIBUTING.md`](CONTRIBUTING.md).

---

## Project Status

| Milestone | Status |
|---|---|
| Lexer, Parser, AST | ✅ Complete |
| Linear Type Checker | ✅ Complete |
| Proof Erasure (IR) | ✅ Complete |
| Bytecode Generator | ✅ Complete |
| Stack-Based VM | ✅ Complete |
| Self-Hosting (Ouroboros Cycle) | ✅ Complete — v1.0.0 |
| Native LLVM Backend | 🔄 In Progress |

---

## License

MIT — see [`LICENSE.md`](LICENSE.md).

Authorship disclosure: This project was produced through a human-directed AI process under the oversight of Kevin Davies. The protocol architecture, source code, and technical design were developed in collaboration with Gemini Pro (Google DeepMind). The written documentation — including this whitepaper, the README, and supporting materials — was drafted using Claude (Anthropic). All AI-generated outputs were produced under the author's direct direction and reviewed prior to publication.

Copyright © 2026 Kevin Davies.
