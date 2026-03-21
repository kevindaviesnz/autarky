# Autarky Whitepaper
## Design, Architecture, and Development of a Self-Hosting Linear Type Compiler

**Version:** 1.0.0  
**Author:** Kevin Davies (human-directed AI authorship)  
**License:** MIT  
**Project Codename:** Ouroboros

---

## Abstract

This document describes the design rationale, architecture, and development methodology behind Autarky — a statically typed, functional systems programming language built on Linear Logic. Autarky's central contribution is a compiler that mathematically proves memory safety at compile time, without a Garbage Collector, without manual allocation, and without runtime type overhead. The compiler is self-hosting: it can compile its own source code, which serves as the primary proof of the system's internal consistency.

---

## 1. Motivation

Memory safety is one of the most consequential unsolved problems in systems programming. Contemporary approaches fall into two broad categories, each with meaningful trade-offs:

**Garbage Collected Languages** (Java, Go, Python) delegate memory management to a runtime process. This eliminates use-after-free and leak bugs but introduces non-deterministic pauses and precludes use in latency-critical or resource-constrained environments.

**Manually Managed Languages** (C, C++) offer maximum control but place the full burden of correctness on the programmer. Buffer overflows, use-after-free vulnerabilities, and memory leaks remain among the most common sources of production failures and security vulnerabilities.

Autarky takes a third path: **formal verification at compile time**, derived from Linear Logic. The compiler acts as a proof assistant that verifies every variable is consumed exactly once, then discards all proof machinery before generating output. The result is a language with the determinism of manual memory management and the safety guarantees of a formal type system.

---

## 2. Theoretical Foundation

### 2.1 Linear Type Theory

Autarky's type system is grounded in **Substructural Logic**, specifically **Linear Logic**, as formalised by Jean-Yves Girard (1987). In classical logic, propositions can be used any number of times. In Linear Logic, each proposition is a *resource* that must be used exactly once.

Mapping this to a programming language yields the following invariant:

> **Every bound variable must be consumed exactly once.**

- Using a variable zero times constitutes a **resource leak** (analogous to a memory leak in C).
- Using a variable more than once constitutes an attempt to **duplicate a resource** (analogous to a use-after-free or data race).

Both violations are statically rejected by the compiler; neither can occur at runtime.

### 2.2 Proof Erasure

Type systems impose overhead only if their machinery persists into the output. Autarky follows the principle of **Proof Erasure**: all type constraints are verified during compilation, then completely stripped from the Intermediate Representation (IR) before code generation. The executed bytecode contains no type metadata and incurs no runtime cost from the type system.

### 2.3 Branch Equivalence

Conditional expressions introduce a structural challenge: if execution can proceed along two distinct paths, each path may consume a different set of resources, violating the linearity invariant at the point of convergence.

Autarky resolves this through **Branch Equivalence**: when a `match` expression splits execution, the type checker clones the current resource environment and checks each branch independently. Both branches must consume the exact same set of outer (captured) variables before control returns to the common continuation. The compiler rejects any program where the resource state at the end of each branch differs.

---

## 3. System Architecture

The Autarky compilation pipeline consists of five sequential modules:

```
Source (.aut)
    │
    ▼
┌─────────────┐
│  Parser     │  parser.rs, ast.rs
│  & AST      │  Lexes source text and constructs a recursive AST
└──────┬──────┘  using μ-types (Mu-types) for self-referential structures
       │
       ▼
┌─────────────┐
│  Linear     │  typecheck.rs
│  Type       │  Enforces the 1:1 consumption invariant and
│  Checker    │  Branch Equivalence across all execution paths
└──────┬──────┘
       │
       ▼
┌─────────────┐
│  Proof      │  ir.rs
│  Erasure    │  Strips type metadata; produces a simplified,
│  (IR)       │  flattened Intermediate Representation
└──────┬──────┘
       │
       ▼
┌─────────────┐
│  Bytecode   │  codegen.rs
│  Generator  │  Linearises the IR tree into a 1D instruction array;
│             │  resolves jump offsets for conditional branches
└──────┬──────┘
       │
       ▼
┌─────────────┐
│  Virtual    │  vm.rs
│  Machine    │  Stack-based execution environment; manages a global
│             │  memory pointer and closure capture semantics
└─────────────┘
```

### 3.1 Parser and Abstract Syntax Tree (`parser.rs`, `ast.rs`)

The front end converts raw `.aut` source text into a deeply nested Abstract Syntax Tree. To represent self-referential structures (including the AST itself) within a sound type system, Autarky uses **μ-types** (Mu-types): recursive type definitions that allow a type to reference itself in a finitely bounded way. This enables the type checker to reason over arbitrarily complex data structures without requiring an escape hatch from the type system.

### 3.2 Linear Type Checker (`typecheck.rs`)

The type checker is the core of the system. It implements what the codebase terms the **Scope Janitor algorithm**: a pass over the AST that tracks the *consumption state* of every bound variable, ensuring the 1:1 invariant holds at every point in the program, including across branching timelines.

Key responsibilities:
- Tracking variable introduction and consumption in a linear context environment.
- Cloning the environment at each `match` expression and verifying Branch Equivalence before merging.
- Detecting leaked variables (unconsumed at end of scope) and duplicated uses.

### 3.3 Intermediate Representation and Proof Erasure (`ir.rs`)

Once the type checker certifies a program's correctness, the IR generator performs Proof Erasure. The deeply nested, type-annotated AST is rewritten into a simplified tree that retains only the computational structure — function application, arithmetic, branching, and pairing — with all type obligations removed.

### 3.4 Bytecode Generator (`codegen.rs`)

The bytecode generator traverses the IR and flattens it into a one-dimensional instruction array. A significant engineering challenge at this stage is **jump offset resolution**: conditional branch instructions must encode, at emit time, the exact number of instructions to skip in each direction. The generator resolves these offsets in a single linearisation pass.

### 3.5 Virtual Machine (`vm.rs`)

The runtime is a stack-based VM that interprets the bytecode instruction array. It manages:

- **The Global Memory Pointer:** A simulated hardware address used to track the allocation of linear resources.
- **Closure Capture:** When a lambda captures outer variables, the VM dynamically bundles the environment into the closure, transferring ownership to the inner function.

---

## 4. The Bootstrapping Sequence (Ouroboros Cycle)

Self-hosting — the ability of a compiler to compile its own source — is the canonical maturity test for a programming language implementation. A self-hosting compiler demonstrates that the language is expressive enough to describe its own computational model, and that the implementation is internally consistent.

Autarky reached self-hosting status through a nine-stage iterative development cycle:

| Stages | Milestone |
|---|---|
| 1–3 | Lexer, Parser, and foundational VM established |
| 4–6 | Linear Type Checker and Branch Equivalence engine implemented |
| 7–8 | Sum Types (`Either`), Product Types (`Pair`), and the Branching Engine completed |
| 9 | **The Ouroboros Cycle.** The Autarky compiler's own source (written in Autarky) was fed into the compiler, which successfully parsed, type-checked, and generated bytecode for its own logic. |

The completion of Stage 9 is designated **Autarky v1.0.0**.

---

## 5. Roadmap: Native LLVM Backend

Autarky currently targets the custom stack-based VM described in Section 3.5. The next major engineering milestone is replacing this VM with a **native LLVM backend**, enabling Autarky to emit optimised `x86_64` and `ARM64` machine code.

### 5.1 Rationale

Autarky's IR has a structural property that makes LLVM translation particularly clean: because every variable in the IR is consumed exactly once, the IR is already in a form closely analogous to LLVM's **Static Single Assignment (SSA)** form — where each variable is assigned exactly once. This means IR nodes map to LLVM IR instructions with minimal transformation overhead.

### 5.2 Implementation Plan

The integration point is the output of `ir.rs` (after Proof Erasure). The planned approach:

1. Introduce the [`inkwell`](https://github.com/TheDan64/inkwell) crate as an LLVM FFI wrapper.
2. Map each Autarky IR node to its LLVM IR equivalent.
3. Replace the `vm.rs` execution path with an LLVM compilation and link step.
4. Target: `autarky build main.aut` produces a standalone native binary.

Contributors interested in this work should review the architecture notes in [`CONTRIBUTING.md`](CONTRIBUTING.md).

---

## 6. Security Considerations

### 6.1 Compiler Signing and Minting Integration

The `atk` compiler binary incorporates a **root-of-trust mechanism** for environments where compiled programs participate in a cryptographic network (such as the Autarky token layer). The `AUTARKY_COMPILER_SECRET` environment variable seeds this trust anchor.

> **Requirements:**
> - A cryptographically secure, uniformly random 32-byte value.
> - Represented as a 64-character lowercase hexadecimal string.
> - Generated using a CSPRNG; do not use a human-chosen value.
>
> **To generate a compliant secret:**
> ```bash
> openssl rand -hex 32
> ```
>
> **This value must be treated as a private key.** It must not be committed to version control, logged, or transmitted over an unencrypted channel. Exposure of this value compromises the root of trust for all signed outputs.

This mechanism is relevant only when the compiler is deployed as part of a cryptographic pipeline. Standard language users do not need to configure it.

### 6.2 Memory Safety Guarantees

The linear type system eliminates the following vulnerability classes at the language level:

- **Memory leaks** (leaked variables are a compile error)
- **Use-after-free** (consumed variables cannot be reused)
- **Double-free** (ownership is tracked; no implicit duplication)
- **Data races on linear resources** (a linear value cannot be simultaneously owned by two consumers)

These guarantees hold for all programs that pass the Autarky type checker.

---

## 7. Conclusion

Autarky demonstrates that Linear Type Theory can be applied to produce a practical, self-hosting programming language in which memory safety is a mathematical property of the compiler, not a convention imposed on the programmer. The system's architecture — from the Scope Janitor algorithm in `typecheck.rs` to Proof Erasure in `ir.rs` — reflects a principled mapping of formal logic onto engineering implementation.

The completion of the Ouroboros Cycle at v1.0.0 validates the internal consistency of the type system. The forthcoming LLVM backend will extend this foundation to produce native binaries competitive with languages offering no comparable safety guarantees.

---

Authorship disclosure: This project was produced through a human-directed AI process under the oversight of Kevin Davies. The protocol architecture, source code, and technical design were developed in collaboration with Gemini Pro (Google DeepMind). The written documentation — including this whitepaper, the README, and supporting materials — was drafted using Claude (Anthropic). All AI-generated outputs were produced under the author's direct direction and reviewed prior to publication.

*End of Whitepaper. Status: Ouroboros Cycle Complete. Version: 1.0.0.*
