---
weight: 4
---

# Idioms and workarounds

When the input language will not take something, this section gives what to write instead. Each idiom is a "you cannot do X, so do Y" pair.

## Panicking operations: constrain the inputs {#panicking-operations}

Indexing, slicing, division, and arithmetic can all panic, and each panic is an outcome a proof must rule out ([the ownership model](language.md#ownership-model)). Rather than leave the obligation open, state the condition that rules the panic out as a precondition, and let callers discharge it. This is the single most common annotation in real code:

```rust
#[requires(input.len() >= 4)]
fn parse_header(input: &[u8]) -> Header { /* reading input[0..4] is now in-bounds */ }
```

The same move handles arithmetic bounds: a `#[requires]` that bounds an input, paired with an `#[ensures]` that bounds the output, keeps every intermediate operation within range.

## Overflow: reason over mathematical integers {#overflow}

Machine arithmetic overflows, and proving it does not can drown a proof in side conditions. State the arithmetic in the contracts over the `Int` model ([refinement and abstraction](specification.md#refinement)), where there is no overflow, and keep machine integers in the implementation. A precondition that bounds the inputs as `Int` values rules out the overflow in the body, and a postcondition over `Int` states what the body computes:

```rust
#[requires(a.to_int() + b.to_int() <= u32::MAX.to_int())]
#[ensures(|r| r.to_int() == a.to_int() + b.to_int())]
fn add(a: u32, b: u32) -> u32 { a + b }
```

## Talking about the result of a mutation {#mutation-results}

When a function mutates through a `&mut`, its postcondition needs to refer to the *updated* value, not the value on entry. Use `future(...)` for the post-state of a mutable argument:

```rust
// `f` here stands for any pure function of the entry value.
#[ensures(|_| future(arr) == &f(*arr))]
fn transform_in_place<const N: usize>(arr: &mut [u8; N]) { /* ... */ }
```

`future(arr)` names the value `arr` holds when the function returns ([the ownership model](language.md#ownership-model)).

## A body that does not extract: make it opaque and model it {#opaque-and-model}

When a function cannot be translated, because it bottoms out in an intrinsic or `unsafe`, do not fight the extraction. Mark the item `#[opaque]` and give it a model, so callers see a well-specified signature while the body is supplied by hand. `core-models` uses the same mechanism for a library item without a translatable body: the item is opaque, and its model carries the meaning. A foreign function or static declared in an `extern` block is the same case: it has a signature but no Rust body (or no initializer), so it is opaque by nature and reached only through a model. A C-variadic signature (`extern "C" fn(fmt: *const c_char, ...)`) is the exception: with no fixed arity it has no arrow type to express, so the value model cannot express its type ([outside the value model](language.md#outside-the-value-model)), and it is out of scope rather than opaque.

## Shared mutable state: thread it explicitly {#shared-state}

Interior mutability is out of the input language ([outside the value model](language.md#outside-the-value-model)), so a design built on `Cell`, `RefCell`, or a shared mutable singleton does not translate. Rewrite it to pass the state in and return the updated state out, or to hold it behind a `&mut` that the caller threads through. The value model then passes the state in and out, and there is no shared mutation left to reason about.
