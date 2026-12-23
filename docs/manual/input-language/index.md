---
weight: 50
---

# Input language

<!--
Maintenance notes. This section states the scope of the input language, what a construct means in the value model, without naming a pipeline; how a backend represents it is on the representation page of that backend. The statuses of the feature tables are computed from features.toml and the FLS test suite, not written here. The hax-lib names of the specification surface must stay in sync with hax-lib/macros/src/implementation.rs and hax-lib/src/. Style: no em-dashes, one line per paragraph and list item; headings carry explicit anchors; keep them stable, since the reasons of the FLS tests cite the sections by name.
-->

hax accepts a subset of Rust, together with a vocabulary from the `hax-lib` crate for stating the properties you want to prove about it. This manual calls the two together the *input language*, and this section describes both. Properties proved about the extracted output hold of the original Rust program, so the verification applies to the code you ship rather than to a separate model of it.

The input language is the same for every backend, so a crate written in it can be extracted with each of them. This section states what a construct means, independent of any backend. How a backend represents that meaning, and where it deliberately leaves a construct out, is on the representation page of the backend: [Lean](../lean/input-language.md), [F\*](../fstar/input-language.md), or [ProVerif](../proverif/input-language.md). The feature tables give the status of each construct on every backend, as the [status vocabulary](#status-vocabulary) explains.

## The basis: the value model and the modeled library {#basis}

The input language rests on two distinct pillars.

1. **The value model fixes which language constructs are in the input language.** Programs are modeled as pure functions over values: a `&mut T` parameter is a value passed in and returned, a panic is an explicit outcome that a program cannot observe, and there are no addresses ([the ownership model](language.md#ownership-model)). A construct that has a meaning in this model is in the input language; one that does not is not.
2. **The modeled library fixes which library items are available.** Standard library items are given hand-written models rather than extracted from their real (often `unsafe` or intrinsic) bodies. These models cover the part of `core` that the value model can describe, plus the modeled `alloc` and `std` containers (`Vec`, `String`, `HashMap`, and the like). The rest of the library surface is out of scope ([the library surface](language.md#library-surface)).

For most items the value model can express the type, and the limit is whether it can describe the behavior. Where a body does not translate, the item becomes *opaque*: its signature is kept, and its body is replaced by a hand-written model. Nothing checks the model against the Rust code, so it is part of the [trusted computing base](../faq/trust.md#hax-specific-components). Where the value model cannot describe the behavior at all, such as a destructor with an observable effect or `Rc::ptr_eq`, the item is out of scope ([the status vocabulary](#status-vocabulary)).

## Status vocabulary {#status-vocabulary}

The feature tables of this section give the status of a construct on each backend, computed from the tests of the FLS test suite that exercise it. The support page of a backend lists these tests with the stage its pipeline reaches on each. A status therefore states what works on a backend today, and the intended language of a backend is everything not marked Unsupported.

| Status | Meaning |
| --- | --- |
| **Supported** | The construct works on the backend, though counts after the status can name forms of it that do not work yet. |
| **Partial** | Only part of the construct is in scope, by the design of the input language or of the backend, and the Notes cell states which part, or, where the backend excludes the rest, its representation page does. A bare Partial means that everything in scope works. |
| **Planned** | The construct is in scope, but the pipeline does not carry it through yet. |
| **Unsupported** | Out of scope by design: the construct has no meaning in the value model ([outside the value model](language.md#outside-the-value-model)), the value model cannot describe its behavior, such as a destructor with an observable effect or `Rc::ptr_eq`, or it is library surface beyond the modeled one ([the library surface](language.md#library-surface)). Where a backend excludes a construct that the input language includes, its representation page gives the reason. Some of this is on the separation-logic horizon, not a permanent boundary. |

A status can carry counts, such as "Supported, 1 of 4 planned": of the four tests of the construct in scope, one does not pass yet. Each count links to the list of the support page that names these tests with their reasons, so "Partial, 5 of 5 planned" means that nothing in scope works yet. A cell can also read:

- **Unconfirmed**: the pipeline carries the construct through, but the backend does not decide the result of its tests.
- **Not tested**: the construct is in scope, but no test of the suite exercises it yet.
- **No effect**: the backend accepts the construct and ignores it.
- **unexpectedly accepted, to be triaged**: the pipeline accepts a test that is out of scope for the backend. The tier of the test or the scope of its row is outdated, or the acceptance is a soundness question.

A status with a dotted underline is set by hand rather than computed, and shows its reason on hover.

Every status rests on the trusted base: the encoding of Rust into the value model and the models of the primitives (machine integers, the safe slice and array operations) and of `core` ([trusted computing base](../faq/trust.md#hax-specific-components)). Where a model limits what you can prove, as for floating point, the row says so.
