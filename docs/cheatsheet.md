# Autarky Quick-Reference Cheat Sheet

> **The Golden Rule:** Every bound variable must be consumed exactly once.

---

## Types

| Type | Description | Example |
|---|---|---|
| `Int` | 64-bit signed integer | `42`, `-7` |
| `Float` | 64-bit floating-point number | `3.14`, `-0.5` |
| `Pair A B` | Product type — holds one `A` and one `B` | `Pair Int Int` |
| `Either A B` | Sum type — holds a `Left A` *or* a `Right B` | `Either Int Int` |
| `A -> B` | Function type — takes `A`, returns `B` | `Int -> Int` |
| `Lin T` | Linear pointer to a `T` (low-level / runtime) | `Lin Type_1` |

---

## Functions and Application

| Operation | Syntax | Notes |
|---|---|---|
| Define a function | `\var : Type . body` | `.` separates signature from body |
| Apply a function | `(func arg)` | Wrap the function in parentheses; place argument after |
| Apply immediately | `( \x : Int . x + 1 ) 42` | Define and call in one expression |

---

## Arithmetic

Both infix and prefix forms are accepted.

| Operation | Infix | Prefix |
|---|---|---|
| Addition | `a + b` | `add a b` |
| Subtraction | `a - b` | `sub a b` |
| Multiplication | `a * b` | `mul a b` |
| Division | `a / b` | `div a b` |
| Equality | `a == b` | — |

All operators consume both operands exactly once and return a single value.

---

## Pairs (Product Types)

| Operation | Syntax | Notes |
|---|---|---|
| Create | `mkpair x y` | Consumes both `x` and `y` |
| Consume | `unpack p into a, b in body` | Consumes `p`; both `a` and `b` must be used exactly once in `body` |

---

## Sum Types (Either)

| Operation | Syntax | Notes |
|---|---|---|
| Wrap Left | `Left x` | Produces `Either T _` |
| Wrap Right | `Right y` | Produces `Either _ T` |
| Consume | `match e with Left a => expr \| Right b => expr` | Both arms must consume the same set of outer variables |

---

## Conditionals

```autarky
if condition then
  expr_a
else
  expr_b
```

Both arms must return the same type and satisfy Branch Equivalence for any captured outer variables.

Use `unit` when a branch needs to return a value but has no meaningful data to provide.

---

## Linear Pointer Primitives

| Operation | Syntax | Notes |
|---|---|---|
| Split to aliases | `split ptr into alias1, alias2 in body` | Consumes `ptr`; produces two read-only aliases |
| Merge to exclusive | `merge alias1 and alias2 into ptr in body` | Consumes both aliases; produces one exclusive pointer |
| Free | `free ptr` | Consumes `ptr` and releases memory |

---

## System Variables

Injected automatically by the runtime when using the `atk` compiler in a minting context.

| Variable | Type | Set by |
|---|---|---|
| `SYS_COMPUTE` | `Int` | `--compute` flag |
| `SYS_CREDITS` | `Int` | `--credits` flag |

Both must be consumed exactly once.

---

## Compiler Errors

| Error | Meaning | Common Cause |
|---|---|---|
| `Variable Leaked` | A variable was never consumed before leaving its scope | Forgot to use an unpacked element; returned a literal without using a captured variable |
| `Unbound Variable` | A variable was referenced after already being consumed, or was never introduced | Used a variable twice; typo in variable name |
| `Branch Mismatch` | The two arms of a `match` or `if` consumed different outer variables | Used an outer variable in one branch but forgot it in the other |

---

## Comments

```autarky
// Single-line comment
/* Multi-line comment */
```

---

## Running a Program

```bash
cargo run --release -- --file my_program.aut
```

| Flag | Default | Description |
|---|---|---|
| `--file` | *(required)* | Path to the `.aut` source file |
| `--compute` | `0` | Initial value of `SYS_COMPUTE` |
| `--credits` | `0` | Initial value of `SYS_CREDITS` |
| `--nonce` | `0` | Monotonic counter included in signed output |


Authorship disclosure: This project was produced through a human-directed AI process under the oversight of Kevin Davies. The protocol architecture, source code, and technical design were developed in collaboration with Gemini Pro (Google DeepMind). The written documentation — including this whitepaper, the README, and supporting materials — was drafted using Claude (Anthropic). All AI-generated outputs were produced under the author's direct direction and reviewed prior to publication.