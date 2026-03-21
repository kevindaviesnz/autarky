# The Autarky Language Reference

A complete guide to writing, understanding, and reasoning about Autarky programs.

---

## Before You Begin: A Different Way of Thinking

If you have written code in Python, JavaScript, Java, or C++, you are used to variables that can be read any number of times:

```python
# Python — perfectly normal
x = 10
print(x)   # use x once
print(x)   # use x again — fine
```

In Autarky, this is a compile-time error. Every variable is a **resource**, and every resource must be consumed **exactly once** — no more, no fewer.

This single rule — called the **linearity invariant** — is not a restriction for its own sake. It is the mechanism by which the compiler mathematically proves your program has no memory leaks and no use-after-free bugs, without a Garbage Collector and without any runtime overhead.

Once you internalise this rule, the rest of the language follows naturally.

---

## Table of Contents

1. [Running Programs](#1-running-programs)
2. [Comments](#2-comments)
3. [Types](#3-types)
4. [The Linearity Invariant](#4-the-linearity-invariant)
5. [Literals and Arithmetic](#5-literals-and-arithmetic)
6. [Functions (Lambdas)](#6-functions-lambdas)
7. [Function Application](#7-function-application)
8. [Pairs (Product Types)](#8-pairs-product-types)
9. [Branching (Sum Types)](#9-branching-sum-types)
10. [Conditionals](#10-conditionals)
11. [Closures and Currying](#11-closures-and-currying)
12. [Linear Resource Primitives](#12-linear-resource-primitives)
13. [Advanced: Linear Pointers](#13-advanced-linear-pointers)
14. [Compiler Errors Reference](#14-compiler-errors-reference)
15. [Complete Examples](#15-complete-examples)
16. [Quick-Reference Cheat Sheet](#16-quick-reference-cheat-sheet)

---

## 1. Running Programs

Autarky source files use the `.aut` extension. To compile and execute a program:

```bash
cargo run --release -- --file my_program.aut
```

**Optional flags:**

| Flag | Type | Default | Description |
|---|---|---|---|
| `--file` | string | *(required)* | Path to the `.aut` source file |
| `--compute` | integer | `0` | Initial value of `SYS_COMPUTE` (see §12) |
| `--credits` | integer | `0` | Initial value of `SYS_CREDITS` (see §12) |
| `--nonce` | integer | `0` | Monotonic counter included in signed output |

**What a successful run produces:**

The compiler type-checks your program, erases the proof, executes the result in the VM, and emits a signed JSON payload:

```json
{
  "payload": "{\"status\":\"success\",\"vm_result\":\"Int(21)\",\"nonce\":0,\"timestamp\":1742523600}",
  "proof_signature": "a3f9...",
  "signer_pubkey": "d4e1..."
}
```

Every output is cryptographically signed by the compiler key. This is covered in §12.

---

## 2. Comments

Autarky supports two comment styles:

```autarky
// This is a single-line comment.

/* This is a
   multi-line comment. */
```

The `#` character is also treated as a line comment in some contexts (used in internal test scripts), but `//` is the preferred style for all new code.

---

## 3. Types

Autarky is statically typed. Every expression has a type known at compile time.

### Primitive Types

| Type | Description | Example Literals |
|---|---|---|
| `Int` | 64-bit signed integer | `42`, `-7`, `0` |
| `Float` | 64-bit floating-point number | `3.14`, `-0.5`, `10.0` |

### Compound Types

| Type | Description | How to Construct | How to Consume |
|---|---|---|---|
| `Pair A B` | A product type holding one `A` and one `B` | `mkpair x y` | `unpack p into a, b in ...` |
| `Either A B` | A sum type holding *either* a `Left A` or a `Right B` | `Left x` / `Right y` | `match e with Left a => ... \| Right b => ...` |
| `A -> B` | A function type: takes `A`, returns `B` | `\x : A . body` | Apply it: `(f arg)` |

### Type Annotations

Types appear in lambda parameter signatures only. You never annotate a return type — the compiler infers it from the body:

```autarky
\x : Int .              // x is an Int
\p : Pair Int Float .   // p is a Pair of Int and Float
\f : Int -> Int .       // f is a function from Int to Int
```

---

## 4. The Linearity Invariant

> **Every bound variable must be consumed exactly once.**

"Consumed" means used in any expression that reads its value — arithmetic, function application, `mkpair`, a `match` scrutinee, etc.

### Zero uses — a leak

```autarky
// ERROR: Variable Leaked — x is never used
\x : Int .
  42
```

### Two uses — a duplicate

```autarky
// ERROR: Unbound Variable — x is consumed by the first use, then referenced again
\x : Int .
  x + x
```

### One use — correct

```autarky
// OK — x is consumed exactly once
\x : Int .
  x + 10
```

### Why this rule guarantees safety

If every variable is consumed exactly once:

- No variable is abandoned → no memory leaks.
- No variable is read after consumption → no use-after-free.
- No variable is simultaneously owned by two code paths → no data races on linear resources.

The compiler verifies all of this at compile time, then discards the proof machinery before generating bytecode — so the executed program carries zero runtime overhead from the type system.

---

## 5. Literals and Arithmetic

### Integer and Float Literals

```autarky
42        // Int
-7        // Int
3.14      // Float
-0.5      // Float
```

`Int` and `Float` are distinct types. You cannot mix them in an arithmetic expression without restructuring.

### Arithmetic Operators

Autarky supports two equivalent syntaxes:

**Infix (preferred):**

```autarky
\a : Int . \b : Int .
  a + b    // addition      — consumes a and b
  a - b    // subtraction   — consumes a and b
  a * b    // multiplication
  a / b    // division
```

**Prefix (used in some internal scripts):**

```autarky
add a b
sub a b
mul a b
div a b
```

Both forms consume both operands exactly once and return a single result. After `a + b`, both `a` and `b` are gone.

### Equality

```autarky
\x : Int .
  x == 42
```

`==` compares two values, consumes both, and returns an `Either` — conventionally `Left` for true and `Right` for false. Use a `match` expression to act on the result (see §9).

---

## 6. Functions (Lambdas)

There are no named top-level function declarations in Autarky. Everything is an anonymous function — a **lambda**.

### Syntax

```
\parameter : Type . body
```

- `\` introduces a lambda.
- The parameter name is followed by its type after `:`.
- `.` separates the signature from the body.
- The body is any expression; it may span multiple lines.

### Examples

```autarky
// Adds 1 to an Int
\x : Int .
  x + 1
```

```autarky
// Swaps the elements of a Pair
\p : Pair Int Int .
  unpack p into a, b in
    mkpair b a
```

Every function takes exactly **one argument**. Multi-argument functions are written as nested lambdas — see §11.

---

## 7. Function Application

To call a function, wrap the function in parentheses and place the argument directly after:

```autarky
( \x : Int . x + 1 ) 42
// Result: 43
```

Applying a variable that holds a function:

```autarky
\f : Int -> Int .
  (f 10)
```

### Nested Application

Each nested call is another pair of parentheses around the inner function:

```autarky
// ((10.5 * 2.0) + 14.0) / 2.0 - 5.0
\init .
  sub
    (div
      (add
        (mul 10.5 2.0)
        14.0
      )
      2.0
    )
    5.0
// Result: 12.5
```

---

## 8. Pairs (Product Types)

A `Pair` bundles two values into a single linear resource. Creating a pair consumes both of its components.

### Creating a Pair

```autarky
mkpair 10 20        // Pair Int Int
mkpair 3.14 42      // Pair Float Int
```

### Consuming a Pair: `unpack`

You cannot read individual fields of a `Pair` directly. You must unpack it, which destroys the pair and introduces two new bound variables — both of which must be consumed exactly once.

```autarky
\p : Pair Int Int .
  unpack p into a, b in
    a + b
```

`p` is consumed by `unpack`. `a` and `b` are each consumed once by the addition.

**Leaking an unpacked variable — error:**

```autarky
\p : Pair Int Int .
  unpack p into a, b in
    a             // ERROR: b is leaked
```

**Using an unpacked variable twice — error:**

```autarky
\p : Pair Int Int .
  unpack p into a, b in
    a + b + a     // ERROR: a is used twice
```

### Nested Pairs

To group more than two values, nest pairs:

```autarky
// Three integers packed together
mkpair 1 (mkpair 2 3)    // Pair Int (Pair Int Int)
```

Unpack from the outside in:

```autarky
\triple : Pair Int (Pair Int Int) .
  unpack triple into first, rest in
    unpack rest into second, third in
      first + second + third
```

---

## 9. Branching (Sum Types)

A `Pair` holds *both* values at once. An `Either` holds *one of two* possible values. This is Autarky's mechanism for conditional logic.

### Constructing an Either

```autarky
Left 42        // Either Int _  — the Left variant, holding 42
Right 3.14     // Either _ Float — the Right variant, holding 3.14
```

### Consuming an Either: `match`

```autarky
\coin_flip : Either Int Int .
  match coin_flip with
    Left  heads_val => heads_val + 100
  | Right tails_val => tails_val - 50
```

`coin_flip` is consumed by `match`. The compiler then checks each branch independently.

### Branch Equivalence

> **Both arms of a `match` must consume the exact same set of outer variables.**

If you capture an outer variable in the `Left` branch, you must also consume it in the `Right` branch — and vice versa. The compiler verifies that both branches leave the resource environment in the same state.

**Violation — `bonus` used in one branch but not the other:**

```autarky
\bonus : Int .
  \coin_flip : Either Int Int .
    match coin_flip with
      Left  v => v + bonus    // bonus consumed here
    | Right v => v            // ERROR: bonus is leaked in this branch
```

**Correct — `bonus` consumed in both branches:**

```autarky
\bonus : Int .
  \coin_flip : Either Int Int .
    match coin_flip with
      Left  v => v + bonus    // bonus consumed
    | Right v => v + bonus    // bonus consumed — branches are balanced
```

This rule ensures the compiler's memory safety proof holds regardless of which branch executes at runtime.

---

## 10. Conditionals

Autarky provides `if/then/else` as a convenient expression for binary conditions:

```autarky
if (byte == 32) then
  (Right (Right unit))      // 32 is Space — whitespace token
else
  if (byte == 97) then
    (Right (Left "a"))      // 97 is 'a' — identifier token
  else
    (Left byte)             // Otherwise — numeric token
```

`if/then/else` is an expression — it returns a value. Both arms must return the same type, and both arms must satisfy Branch Equivalence for any captured outer variables.

### The `unit` Value

`unit` is a value that carries no data. It is used when a branch needs to return *something* without returning meaningful content:

```autarky
if condition then
  Left some_value
else
  Right unit          // "nothing to return on this path"
```

---

## 11. Closures and Currying

### Closures

A lambda can reference variables from its enclosing scope. When it does, those variables are **captured** — ownership transfers into the inner function, and they are consumed when the inner function is eventually called.

```autarky
\y : Int .
  (\x : Int . x + y)
```

The outer function returns the inner function. `y` now belongs to the closure. It will be consumed when the inner lambda is applied to an argument.

### Currying (Multi-Argument Functions)

Because every function takes exactly one argument, functions of multiple arguments are written as nested lambdas — each returning the next function:

```autarky
// A function of two Ints, returning their sum
\x : Int .
  \y : Int .
    x + y
```

This has type `Int -> (Int -> Int)`.

**Apply both arguments at once:**

```autarky
( (\x : Int . \y : Int . x + y) 10 ) 32
// Result: 42
```

**Apply partially — capture the first argument into a closure:**

```autarky
// Step 1: apply 10, producing a closure with x = 10 captured
\add_ten : Int -> Int .
  // Step 2: apply 32 to the closure
  (add_ten 32)
// Result: 42
```

---

## 12. Linear Resource Primitives

When a program is run through the `atk` compiler in a minting context, two special linear variables are automatically injected into scope before your program begins:

| Variable | Type | Source | Description |
|---|---|---|---|
| `SYS_COMPUTE` | `Int` | `--compute` flag | A budget of computational units available to this execution |
| `SYS_CREDITS` | `Int` | `--credits` flag | A budget of protocol credits available to this execution |

These are **linear variables** — they must be consumed exactly once, just like any other. A program that ignores either will be rejected by the type checker.

```autarky
// Run with: cargo run --release -- --file this.aut --compute 3 --credits 5
// Result: (3 * 10) + 5 = 35
add
  (mul SYS_COMPUTE 10)
  SYS_CREDITS
```

`SYS_COMPUTE` is consumed by `mul`; `SYS_CREDITS` is consumed by `add`.

### Signed Output

Every execution produces a signed JSON payload. The signature is produced using the compiler's Ed25519 signing key, configured via `AUTARKY_COMPILER_SECRET` or generated locally on first run. This allows any Autarky execution result to be verified by a third party.

```json
{
  "payload": "{\"status\":\"success\",\"vm_result\":\"Int(35)\",\"nonce\":0,\"timestamp\":1742523600}",
  "proof_signature": "a3f9...",
  "signer_pubkey": "d4e1..."
}
```

The `--nonce` flag supplies a monotonically increasing counter, which prevents replay of previously signed results.

---

## 13. Advanced: Linear Pointers

The test suite exposes a set of lower-level linear pointer primitives used internally by the VM. General programs do not require these; they are relevant when working on the runtime or experimenting with explicit memory management.

### `Lin` Type Qualifier

`Lin T` marks a pointer to a `T` as a linear resource at the memory level:

```autarky
\target_ptr : Lin Type_1 .
  ...
```

A `Lin T` value must be consumed — freed or transferred — exactly once, just like any other linear variable.

### `split` and `merge`

By default, a `Lin` pointer is exclusive: exactly one reference exists. `split` creates two read-only aliases from an exclusive pointer, consuming the original:

```autarky
split target_ptr into read_alias_1, read_alias_2 in
  ...
```

`target_ptr` is gone. `read_alias_1` and `read_alias_2` are read-only views of the same memory. To recover an exclusive pointer, use `merge`:

```autarky
merge read_alias_1 and read_alias_2 into exclusive_ptr in
  ...
```

Both aliases are consumed. `exclusive_ptr` is a new exclusive pointer to the same memory.

### `free`

`free` consumes a `Lin` pointer and releases the underlying memory. It is the terminal operation for any `Lin` value:

```autarky
free exclusive_ptr
```

After `free`, the pointer is consumed and the memory is released. It cannot be referenced again.

**Complete example — split, merge, and free with Branch Equivalence:**

```autarky
( \target_ptr : Lin Type_1 .
    split target_ptr into read_alias_1, read_alias_2 in
      merge read_alias_1 and read_alias_2 into exclusive_ptr in
        if True then
          (free exclusive_ptr)   // exclusive_ptr consumed here
        else
          (free exclusive_ptr)   // exclusive_ptr consumed here too — branches balanced
) memory_ptr
```

Both arms of the `if` call `free`, satisfying Branch Equivalence.

---

## 14. Compiler Errors Reference

When a program violates the linearity invariant, the type checker rejects it before producing any bytecode. There are three distinct error conditions.

### `Variable Leaked`

A bound variable reached the end of its scope without being consumed.

**Common causes:**
- Forgetting to use one element after an `unpack`.
- Returning a literal without using a captured variable.
- Consuming a variable in one branch of a `match` but not the other.

```autarky
// ERROR: b is never used after unpack
\p : Pair Int Int .
  unpack p into a, b in
    a + 1
```

**Fix:** Ensure every variable introduced by a lambda, `unpack`, or `match` is used exactly once before the scope closes.

---

### `Unbound Variable`

A variable name was used that does not exist in the current scope — either it was never introduced, or it has already been consumed.

**Common causes:**
- Referencing a variable after passing it to a function.
- Typo in a variable name.
- Using a variable outside its binding scope (e.g., after the body of an `unpack`).

```autarky
// ERROR: x has already been consumed by the first addition
\x : Int .
  (x + 1) + x
```

**Fix:** Each variable may only appear once as a value being consumed. If the same value is needed in two places, restructure the program to carry two copies in a `Pair`.

---

### `Branch Mismatch`

The two arms of a `match` or `if/then/else` consumed different sets of outer variables, violating Branch Equivalence.

**Common causes:**
- Using an outer variable in one branch and forgetting it in the other.
- Introducing a variable before a `match` and consuming it inside only one arm.

```autarky
// ERROR: bonus is consumed in Left but leaked in Right
\bonus : Int .
  \coin : Either Int Int .
    match coin with
      Left  v => v + bonus    // bonus consumed
    | Right v => v            // bonus is leaked — branch mismatch
```

**Fix:** Every outer variable captured by any branch of a `match` or `if` must be consumed in *all* branches.

---

## 15. Complete Examples

### Example 1: Adding a Pair

```autarky
// Takes a Pair of Ints and returns their sum.
( \input : Pair Int Int .
    unpack input into a, b in
      a + b
) (mkpair 10 11)
// Result: 21
```

### Example 2: Branching on an Either

```autarky
// Adds 100 to a Left value; subtracts 50 from a Right value.
( \coin_flip : Either Int Int .
    match coin_flip with
      Left  heads_val => heads_val + 100
    | Right tails_val => tails_val - 50
) (Left 10)
// Result: 110
```

### Example 3: Swapping a Pair

```autarky
// Swaps the two elements of a Pair.
( \p : Pair Int Int .
    unpack p into a, b in
      mkpair b a
) (mkpair 3 7)
// Result: Pair(7, 3)
```

### Example 4: Curried Addition

```autarky
// A two-argument add via currying — apply 10, then 32.
( ( \x : Int . \y : Int . x + y ) 10 ) 32
// Result: 42
```

### Example 5: Nested Float Arithmetic

```autarky
// Formula: ((10.5 * 2.0) + 14.0) / 2.0 - 5.0
\init .
  sub
    (div
      (add
        (mul 10.5 2.0)
        14.0
      )
      2.0
    )
    5.0
// Result: 12.5
```

### Example 6: Using System Resources

```autarky
// Run with: --compute 3 --credits 5
// Computes (3 * 10) + 5 = 35, consumes both SYS_COMPUTE and SYS_CREDITS.
add
  (mul SYS_COMPUTE 10)
  SYS_CREDITS
```

### Example 7: A Simple Lexer Step

```autarky
// Classifies a single byte value as a number, identifier, or whitespace.
( \byte : Int .
    if (byte == 32) then
      (Right (Right unit))      // Space — whitespace token
    else
      if (byte == 97) then
        (Right (Left "a"))      // ASCII 'a' — identifier token
      else
        (Left byte)             // Anything else — treat as number
) 97
// Result: Right(Left("a"))
```

---

## 16. Quick-Reference Cheat Sheet

### Types

| Type | Description |
|---|---|
| `Int` | 64-bit signed integer |
| `Float` | 64-bit floating-point |
| `Pair A B` | Product type: holds one `A` and one `B` simultaneously |
| `Either A B` | Sum type: holds a `Left A` *or* a `Right B` |
| `A -> B` | Function type: takes `A`, returns `B` |
| `Lin T` | Linear pointer to a `T` (low-level / runtime use) |

### Expressions

| Construct | Syntax |
|---|---|
| Lambda | `\x : T . body` |
| Application | `(func arg)` |
| Addition | `a + b` or `add a b` |
| Subtraction | `a - b` or `sub a b` |
| Multiplication | `a * b` or `mul a b` |
| Division | `a / b` or `div a b` |
| Equality | `a == b` |
| Make Pair | `mkpair x y` |
| Unpack Pair | `unpack p into a, b in body` |
| Make Left | `Left x` |
| Make Right | `Right y` |
| Match | `match e with Left a => expr \| Right b => expr` |
| Conditional | `if cond then expr else expr` |
| Unit | `unit` |

### Linear Pointer Primitives

| Construct | Syntax |
|---|---|
| Split to read aliases | `split ptr into alias1, alias2 in body` |
| Merge back to exclusive | `merge alias1 and alias2 into ptr in body` |
| Free a pointer | `free ptr` |

### System Variables (injected by runtime)

| Variable | Type | Set by |
|---|---|---|
| `SYS_COMPUTE` | `Int` | `--compute` flag |
| `SYS_CREDITS` | `Int` | `--credits` flag |

### Compiler Errors

| Error | Meaning |
|---|---|
| `Variable Leaked` | A variable was never consumed before leaving its scope |
| `Unbound Variable` | A variable was used after already being consumed, or was never introduced |
| `Branch Mismatch` | The two arms of a `match` or `if` consumed different outer variables |

### Comment Syntax

```autarky
// Single-line comment
/* Multi-line comment */
```

Authorship disclosure: This project was produced through a human-directed AI process under the oversight of Kevin Davies. The protocol architecture, source code, and technical design were developed in collaboration with Gemini Pro (Google DeepMind). The written documentation — including this whitepaper, the README, and supporting materials — was drafted using Claude (Anthropic). All AI-generated outputs were produced under the author's direct direction and reviewed prior to publication.