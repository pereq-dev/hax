---
weight: 2
---

# Specification surface

Beyond the Rust it accepts, the input language includes a vocabulary for *stating properties* and *supplying models*, provided by the `hax-lib` crate. These constructs compile away to nothing in an ordinary Rust build. This vocabulary is also the mechanism behind opaque items (see [the basis](index.md#basis)): an opaque item plus a specification.

## Contracts {#contracts}

Contracts attach pre- and post-conditions to a function, and measures to recursive functions and loops.

- `#[requires(cond)]` states a precondition: a boolean expression over the function's arguments that callers must establish.
- `#[ensures(|result| cond)]` states a postcondition as a closure binding the return value, so the condition can relate inputs to `result`.
- `#[ensures_ref(|result| cond)]` is the same, but the closure binds the return value by reference (`&T`).
- `future(x)`, used inside a postcondition, names the post-state of a mutable argument `x`: its value when the function returns ([the ownership model](language.md#ownership-model)). This is how a postcondition talks about what a `&mut` mutation produced rather than the value on entry; the worked idiom is in [talking about a mutation](idioms.md#mutation-results).
- `#[decreases(measure)]` gives a termination measure for a recursive function, which a backend may require to rule out non-termination ([loops and recursion](language.md#loops)).
- `#[attributes]` on an `impl` block or a trait enables `#[requires]`, `#[ensures]`, and `#[decreases]` on the methods inside it.
- `loop_invariant!` and `loop_decreases!(measure)` play the same roles inside a loop body. The invariant holds on every iteration: in a `for` loop it is a closure over the loop's index (`loop_invariant!(|i| cond)`), and in a `while` loop a plain proposition (`loop_invariant!(cond)`). The measure is a termination measure of the loop.

<!-- fls-features: contracts -->

```rust
#[requires(divisor != 0)]  // rules out the division by zero
fn divide(dividend: u32, divisor: u32) -> u32 {
    dividend / divisor
}

#[ensures(|result| result >= x && result >= y)]
fn max(x: u32, y: u32) -> u32 {
    if x > y { x } else { y }
}
```

## Logic and propositions {#logic}

Contract conditions are ordinary Rust booleans where that suffices, but proof obligations often need quantifiers and implication, which Rust booleans cannot express. The `Prop` type is the language of logical propositions for exactly this. It carries the usual connectives (`and`, `or`, `not`, `implies`, equality) and the quantifiers `forall` and `exists`. The connectives `and`, `or`, and `not` are methods on `Prop` (also available as the operators `&`, `|`, `!`), while `implies`, equality, and the quantifiers are free functions, the quantifiers taking a closure over the bound variable. `implies!(a, b)` is the lazy form of `implies`: it evaluates `b` only when `a` holds, for a `b` that is only well-defined under `a`, such as an index guarded by a bounds check:

```rust
// For all i in bounds, the buffer is zeroed.
forall(|i: usize| implies!(i < buf.len(), buf[i] == 0))
```

The `ToProp` trait lifts a plain `bool` into a `Prop`, so boolean and propositional conditions compose. Two macros drive props at specific program points: `assert_prop!(p)` records a proposition to prove there, and `assume!(p)` introduces one as a hypothesis without proof (a deliberate, auditable addition to what you trust). `hax_lib::assert!(cond)` behaves like `assert!` in Rust and carries the check into the model as an assertion; `hax_lib::debug_assert!` behaves like `debug_assert!` in Rust and disappears from the model. A plain `assert!` is an ordinary panic ([the ownership model](language.md#ownership-model)).

<!-- fls-features: logic -->

## Refinement and abstraction {#refinement}

Two mechanisms let you state properties in terms of cleaner mathematical objects than the machine types a program actually runs on.

**Refinement types.** `#[refinement_type(|x| invariant)]` defines a base type carrying a logical invariant, so the invariant travels with every value of that type instead of being restated at each use. The `Refinement` trait gives the carved-out type its constructor and projection, and `RefineAs` connects a base value to its refined form. A `NonZeroU32`-style bound, or "an index known to be in range," is a natural fit.

**The mathematical-integer model.** Machine integers overflow; mathematical integers do not, and proofs are far easier over the latter. The `Int` type is an arbitrary-precision integer, written with the `int!` literal macro, with `ToInt` lifting a machine integer into it and `Int` methods such as `pow2` and `rem_euclid`. You state contracts in `Int`, while the implementation keeps computing with machine integers ([overflow](idioms.md#overflow)).

**Abstraction and concretization.** More generally, `Abstraction` and `Concretization` relate a concrete representation to an abstract model of it (for example, a byte array abstracted as the number it encodes). This is the idiom for proving a fast concrete implementation matches a simple abstract specification.

<!-- fls-features: refinement -->

## Controlling extraction and supplying models {#supplying-models}

This is the toolkit for items without a translatable body (see [the basis](index.md#basis)): deciding what crosses into the model and, where a body cannot be translated, supplying its meaning by hand.

- `#[opaque]` hides a function body or a type's representation, keeping the signature while dropping the implementation. `#[transparent]` keeps the body of an item that the [`-i` flag](../faq/include-flags.md) would otherwise reduce to its signature.
- The model of an opaque item is supplied on the target side, written by hand or, for a library item, shipped by `core-models`; for Lean, the [representation page](../lean/input-language.md#opaque-items) says where it goes. A library item outside the modeled surface can be given a model by hand in the same way. A function declared in an `extern` block, unless it is C-variadic, is an opaque item.
- `#[exclude]` leaves an item out of the extraction. `#[include]` extracts an item that the [`-i` flag](../faq/include-flags.md) would otherwise exclude.
- `#[lemma]` marks an item as a proof obligation or reusable fact rather than executable code.

<!-- fls-features: extraction -->
