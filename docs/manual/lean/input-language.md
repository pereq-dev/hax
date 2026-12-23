---
weight: 40
---

# Representation in Lean

This page describes how the Lean backend represents the [input language](../input-language/index.md), which states what each construct means. It assumes you know the [specification surface](../input-language/specification.md) of the input language. The [Rust support](support.md) page records how far the backend gets on each construct today.

## The pipeline {#pipeline}

```
Rust --Charon--> LLBC --Aeneas--> Lean
```

Charon lowers the Rust program to LLBC, a borrow-aware intermediate language, and Aeneas turns LLBC into a pure functional model in Lean. hax carries the [specification surface](../input-language/specification.md) along this path.

## Panics and divergence: the `RustM` monad {#rustm}

Every extracted function returns its result in the `RustM` monad, which has three outcomes: `ok` with the result, `fail` for a panic, an arithmetic overflow, a failed bounds check, or an abort, and `div` for a computation that does not terminate. A proof that a function does not panic is a proof that it never returns `fail`. Rust's own `Result<T, E>` is an ordinary inductive type inside the `ok` outcome.

## Mutable borrows: backward functions {#backward-functions}

A `&mut T` parameter becomes an input of type `T`, and the updated value becomes part of the output. A function that returns a mutable borrow, such as

```rust
fn first_mut(v: &mut Vec<u32>) -> &mut u32 { &mut v[0] }
```

becomes two things: a *forward* result, the `u32` at index 0, and a *backward function*, which takes the possibly updated `u32` and writes it back into the `Vec`, yielding the updated `Vec`. The caller applies the backward function where the borrow ends. Closures that mutate their captures, and iterators advanced through `next`, use the same mechanism. In a postcondition, `future(x)` names the value the backward function writes back for the argument `x`.

## Loops and recursion {#loops}

A loop becomes a recursive function over the loop state. Neither loops nor recursive functions need a termination measure: a computation that does not terminate is the `div` outcome. The extraction ignores `#[decreases]`, so termination is not proven. An extraction that uses `loop_invariant!` or `loop_decreases!` does not elaborate yet, since the Lean library has no definitions for the functions they expand to.

## Traits {#traits}

A trait becomes a structure whose fields are its methods, associated types, and associated constants, and an impl becomes a value of that structure. A function with a trait bound takes the instance as an explicit argument, and a call passes the instance of the impl that resolves the bound.

## Opaque items {#opaque-items}

An opaque item, and a function declared in an `extern` block, is declared as an axiom in the `Assumptions` files of the generated package ([quick start](quick_start.md)). The proofs see the definition written there by hand, or the one `core-models` ships for a library item.

## Item selection {#item-selection}

Which items are extracted is set by the `include`, `exclude`, and `opaque` keys of a scenario in `hax.toml` ([scenario keys](../tools.md#scenario-keys)). The attributes `#[exclude]` and `#[opaque]` have the same effect on single items. The attributes `#[include]` and `#[transparent]` override the [`-i` flag](../faq/include-flags.md), which this backend does not have, so they have no effect here; the `include` key takes the place of `#[include]`, and the `opaque` and `default-opaques` keys decide what is opaque in place of `#[transparent]`.
