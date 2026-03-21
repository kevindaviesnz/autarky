# Autarky — Frequently Asked Questions

---

**Q: What is a Linear Type System and why does it matter?**

Most languages handle memory in one of two ways: either you manage it manually (C, C++) or a Garbage Collector does it for you at runtime (Java, Python, Go). Both approaches have costs — manual management is error-prone, and GC introduces non-deterministic pauses.

Autarky takes a third approach. It uses a **Linear Type System** rooted in Substructural Logic, where every variable is treated as a resource that must be consumed exactly once. If you forget to use a variable (a memory leak) or try to use it twice (a use-after-free), the compiler rejects the program before it ever runs. Safety is a mathematical property of the compiler, not a convention imposed on the programmer.

---

**Q: If there is no Garbage Collector, how does it run efficiently?**

Through a principle called **Proof Erasure**. During compilation, the type checker rigorously validates that every variable is consumed exactly once — this is the "proof" that the program is memory-safe. Once that proof is complete, the compiler discards all type metadata entirely. The bytecode that reaches the Virtual Machine contains no type constraints and incurs zero runtime overhead from the type system.

---

**Q: What does "self-hosting" mean, and why does it matter?**

Every compiler is itself a program, and that program has to be written in something. The initial Autarky compiler was written in Rust. Self-hosting means the compiler can now compile its own source code — written in Autarky — and produce correct output.

This matters because it is the canonical test of a language's expressive completeness and internal consistency. A compiler that can process its own logic has been validated against the most complex program it is likely to encounter. The moment Autarky achieved this was designated the **Ouroboros Cycle** and marks the v1.0.0 release.

---

**Q: How does branching work without breaking the memory rules?**

This was one of the most significant engineering challenges in the design. When execution splits — in a `match` expression or an `if/then/else` — the type checker clones the current resource environment and checks each branch independently. This produces the **Branch Equivalence** requirement:

> Both arms of a `match` must consume the exact same set of outer variables.

If a captured variable is consumed in the `Left` branch, it must also be consumed in the `Right` branch. The compiler verifies that both execution paths leave memory in an identical state before they converge. Any program where the branches differ is rejected.

This ensures the memory safety proof holds regardless of which path is taken at runtime.

---

**Q: Can Autarky represent complex or recursive data structures?**

Yes. Autarky uses **μ-types** (Mu-types) — a type-theoretic construct that allows a type to reference itself in a finitely bounded way. This is what enables the compiler's own Abstract Syntax Tree to be represented within the type system. The linearity invariant is maintained across recursive structures: consuming a recursive value recursively consumes all of its contained resources.

---

**Q: What are `SYS_COMPUTE` and `SYS_CREDITS`?**

These are linear variables automatically injected into scope by the `atk` compiler when a program is run in a minting context. They represent budgets — of compute units and protocol credits — that the program is permitted to consume. Because they are linear, a program that ignores either one will fail to compile.

They are set via the `--compute` and `--credits` command-line flags and are consumed like any other `Int` variable.

---

**Q: Why does every execution produce a signed JSON payload instead of plain output?**

Autarky is designed to operate in environments where the correctness and provenance of a computation must be verifiable by a third party. Every execution is signed with an Ed25519 key derived from `AUTARKY_COMPILER_SECRET` (or a locally generated key on first run). The signature covers the result, a timestamp, and a nonce — allowing any recipient to verify that the output came from a specific compiler instance and has not been replayed or tampered with.

---

**Q: What is next for Autarky?**

The primary open milestone is a **native LLVM backend**. Currently, Autarky compiles to bytecode for its own stack-based Virtual Machine. The next step is to map Autarky's Intermediate Representation — which is already in a simplified, memory-safe form after Proof Erasure — directly onto LLVM's Static Single Assignment (SSA) form. This will allow Autarky to emit optimised native binaries for `x86_64` and `ARM64` targets without a VM intermediary.

See [CONTRIBUTING.md](CONTRIBUTING.md) for how to help with the LLVM integration.

Authorship disclosure: This project was produced through a human-directed AI process under the oversight of Kevin Davies. The protocol architecture, source code, and technical design were developed in collaboration with Gemini Pro (Google DeepMind). The written documentation — including this whitepaper, the README, and supporting materials — was drafted using Claude (Anthropic). All AI-generated outputs were produced under the author's direct direction and reviewed prior to publication.