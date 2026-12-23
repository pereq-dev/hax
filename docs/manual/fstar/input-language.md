---
weight: 40
---

# Representation in F\*

This page describes how the F\* backend represents the [input language](../input-language/index.md), which states what each construct means. It assumes you know the [specification surface](../input-language/specification.md) of the input language. The [Rust support](support.md) page records how far the backend gets on each construct today.

## The pipeline {#pipeline}

The F\* backend goes through the hax frontend and the hax engine, not through Charon and Aeneas. The engine translates the Rust program into pure F\* functions: a `&mut` parameter becomes a value passed in and returned, and a mutation through a `&mut` that the engine cannot rewrite this way is rejected. The models of `core` and of the containers come from the F\* library of hax.

## Panic freedom {#panic-freedom}

F\* accepts a program only once it proves the program free of panics. An operation that can panic, such as an addition that can overflow, an out-of-bounds index, or an `unwrap`, needs a precondition or a loop invariant that rules the panic out. Code that panics by design is therefore outside the input language of this backend, although the input language includes it as an explicit outcome.

For the FLS test suite this means that a test whose example panics by design is `unsupported` for F\* while it is `supported` for Lean. A test whose operation can panic only for inputs it never passes is given a precondition instead. Where the operation sits inside a loop, ruling the panic out needs `loop_invariant!`, which the Lean backend cannot elaborate yet; since both backends run the same test, only the test of `loop_invariant!` itself carries one, and the other such tests stay `planned` for F\*.

## Termination {#termination}

F\* also proves that the program terminates. A recursion over the structure of a value and a `for` loop over a range or a slice need no annotation. A `while` loop needs a termination measure given with `loop_decreases!`, and a recursive function that does not follow the structure of a value needs one given with `#[decreases]`. A `#[decreases]` measure of a machine integer type is not proven yet, since the engine passes it to F\* unconverted and F\* does not order it.

In the FLS test suite, only the test of `loop_decreases!` itself carries the measure, since the Lean backend cannot elaborate it yet, so the other tests with a `while` loop stay `planned` for F\*.
