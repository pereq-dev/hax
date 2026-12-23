---
weight: 40
---

# Representation in ProVerif

This page describes how the ProVerif backend represents the [input language](../input-language/index.md), which states what each construct means. It assumes you know the [basis](../input-language/index.md#basis) of the input language. The [Rust support](support.md) page records how far the backend gets on each construct today.

## The term model {#term-model}

The ProVerif backend goes through the hax engine and extracts a symbolic model of a protocol, in which every Rust type collapses to `bitstring`, every value is a term, and a function is a `letfun` that builds or destructs terms. The model computes only on constructors, term equality, `± 1`, and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16. It leaves other integer arithmetic, casts, and library operations without a model uninterpreted. The backend unrolls a `for` loop up to three iterations over an array literal such as `[a, b, c]` or over a range `0..n`; the result of a loop with more iterations or over another collection is uninterpreted, and a loop without a result skips the iterations it does not unroll.

The semantic oracle of the FLS test suite therefore does not decide a test whose value depends on an uninterpreted operation. Such a test is [unconfirmed](support.md#unconfirmed) rather than planned.

## Subset {#subset}

The backend accepts the subset of the input language that its term model expresses. A construct outside this subset is unsupported on ProVerif:

- `while` loops, `loop` loops other than an empty `loop {}`, which only diverges, and loops left early with `return` or `break`; the other `for` loops are in the subset, unrolled as the [term model](#term-model) describes;
- recursive functions;
- closures, and functions used as values;
- calls of a trait item on a type parameter or through a trait object, since the model erases types and resolves every call to an impl of the crate;
- const generic parameters read as values;
- a `Result` that is neither returned nor consumed at once, and code that recovers from an `Err`, since the default model of [errors](index.md#errors) ends the trace on every `Err`.

The option `--result-errors` models errors as values and lifts most of the restriction on `Result`. The FLS test suite runs the backend without it, so a test that stores, compares, or recovers from a `Result` is `unsupported` for ProVerif.

Everything else is in the subset, and the [planned constructs](support.md#planned) list where the pipeline does not carry it through yet.
