# Autarky 101: The Linear Programmer's Guide

Welcome to Autarky. If you are coming from Python, JavaScript, or C++, you are about to encounter a different way of thinking about variables and memory — one that is stricter, but also more powerful in what it guarantees.

Autarky has no Garbage Collector and requires no manual `malloc` or `free` calls. Instead, it uses a **Linear Type System**: the compiler mathematically proves your program is memory-safe before it runs, then discards all proof overhead before executing.

---

## The Golden Rule: Use Every Variable Exactly Once

In Autarky, every variable is a resource. Once bound, it must be consumed — used in an expression that reads its value — exactly once. You cannot ignore it, and you cannot use it twice.

If you violate this rule, the compiler rejects your program before producing any output. This is not a runtime error; it is a compile-time guarantee.

```autarky
// OK — x is consumed exactly once
\x : Int .
  x + 10
```

```autarky
// ERROR: Variable Leaked — x is bound but never used
\x : Int .
  42
```

```autarky
// ERROR: Unbound Variable — x is consumed by the first use, then referenced again
\x : Int .
  x + x
```

This rule is what allows Autarky to guarantee, mathematically, that your program will never have a memory leak or a use-after-free bug.

---

## 1. Functions and Basic Arithmetic

Autarky is a functional language. There are no named top-level functions — everything is built from anonymous functions called **lambdas**.

The syntax for a lambda is:

```
\parameter : Type . body
```

- `\` introduces the function.
- The parameter name is followed by its type.
- `.` separates the signature from the body.

```autarky
// Takes an Int and adds 10. x is used exactly once.
\x : Int .
  x + 10
```

The four arithmetic operators — `+`, `-`, `*`, `/` — each consume both of their operands and return a single value. You can also use the prefix forms `add`, `sub`, `mul`, `div`.

```autarky
// Nested arithmetic: ((10.5 * 2.0) + 14.0) / 2.0 - 5.0
\init .
  sub
    (div
      (add (mul 10.5 2.0) 14.0)
      2.0
    )
    5.0
// Result: 12.5
```

---

## 2. Working with Multiple Values — Pairs

Because every function takes exactly one argument, Autarky groups multiple values together using a **Pair**.

Create a Pair with `mkpair`:

```autarky
mkpair 10 20    // Pair Int Int
```

`mkpair` consumes both of its arguments. To use the values inside a Pair, you must **unpack** it. Unpacking destroys the Pair and introduces two new bound variables — both of which must be consumed exactly once:

```autarky
// Takes a Pair of Ints and returns their sum
\input : Pair Int Int .
  unpack input into a, b in
    a + b
```

`input` is consumed by `unpack`. `a` and `b` must each be used once inside the body.

```autarky
// ERROR: b is leaked after unpack
\input : Pair Int Int .
  unpack input into a, b in
    a + 1
```

To group more than two values, nest pairs:

```autarky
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

## 3. Making Decisions — Sum Types

A `Pair` holds both values simultaneously. An `Either` holds one of two possible values — either a `Left` or a `Right`. This is how Autarky handles conditional logic.

Construct an `Either`:

```autarky
Left 42        // the Left variant
Right 99       // the Right variant
```

Consume it with `match`:

```autarky
\coin_flip : Either Int Int .
  match coin_flip with
    Left  heads_val => heads_val + 100
  | Right tails_val => tails_val - 50
```

`coin_flip` is consumed by `match`. The compiler then checks both branches independently.

### Branch Equivalence

The most important rule for `match` expressions:

> **Both arms must consume the exact same set of outer variables.**

If you use a captured variable in the `Left` branch, you must also use it in the `Right` branch — and vice versa.

```autarky
// ERROR: bonus is used in Left but leaked in Right
\bonus : Int .
  \coin_flip : Either Int Int .
    match coin_flip with
      Left  v => v + bonus
    | Right v => v
```

```autarky
// OK — bonus is consumed in both branches
\bonus : Int .
  \coin_flip : Either Int Int .
    match coin_flip with
      Left  v => v + bonus
    | Right v => v + bonus
```

This rule ensures the compiler's memory safety proof holds regardless of which branch executes at runtime.

Autarky also provides `if/then/else` for simpler conditionals:

```autarky
if (x == 0) then
  Left unit
else
  Right x
```

Both arms must consume identical outer variables and return the same type.

---

## 4. Closures and Currying

### Closures

A lambda can reference variables from its enclosing scope. When it does, those variables are **captured** — ownership transfers into the inner function, and they will be consumed when that function is eventually called.

```autarky
// The inner function captures y; y is consumed when the closure is applied
\y : Int .
  (\x : Int . x + y)
```

### Currying — Functions of Multiple Arguments

Because every function takes exactly one argument, functions that need multiple values are written as nested lambdas:

```autarky
// A two-argument addition
\x : Int .
  \y : Int .
    x + y
```

Apply both arguments in two steps:

```autarky
( (\x : Int . \y : Int . x + y) 10 ) 32
// Result: 42
```

Or apply only the first to produce a new function with `x` already captured:

```autarky
// Partially applied: add_ten is (Int -> Int) with x = 10 captured
\add_ten : Int -> Int .
  (add_ten 32)
// Result: 42
```

---

## 5. Applying Functions

To call a function immediately, wrap it in parentheses and place the argument after it:

```autarky
// Define and immediately call
( \x : Int . x + 1 ) 42
// Result: 43
```

To call a function stored in a variable:

```autarky
\f : Int -> Int .
  (f 10)
```

---

## Summary Checklist

Before submitting a program, verify:

- Every variable is used exactly once — no more, no fewer.
- Every `Pair` is unpacked before its contents are used.
- Every `unpack` binds two variables, and both are consumed in the body.
- Both arms of every `match` and `if/then/else` consume the same outer variables.
- No value is duplicated — if you need a value in two places, carry two copies in a `Pair`.

---

## Next Steps

- **[CHEATSHEET.md](CHEATSHEET.md)** — a compact syntax reference for all types, operators, and keywords.
- **[FAQ.md](FAQ.md)** — answers to common questions about the type system and compiler design.
- **[LANGUAGE.md](LANGUAGE.md)** — the complete language reference, including advanced features, the `Lin` pointer system, and system resource primitives.
- **[CONTRIBUTING.md](CONTRIBUTING.md)** — architecture overview and guide for contributors.


Authorship disclosure: This project was produced through a human-directed AI process under the oversight of Kevin Davies. The protocol architecture, source code, and technical design were developed in collaboration with Gemini Pro (Google DeepMind). The written documentation — including this whitepaper, the README, and supporting materials — was drafted using Claude (Anthropic). All AI-generated outputs were produced under the author's direct direction and reviewed prior to publication.