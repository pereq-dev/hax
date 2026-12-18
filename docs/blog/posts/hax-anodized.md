---
authors:
  - clement
  - maxime
title: "Rust-written specs with anodized"
date: 2026-12-17
---

hax 0.5 ships with early support for [anodized](https://anodized.rs), a library
that offers a prettier way of annotating Rust code with specifications written
in Rust (supported by [the Beneficial AI
foundation](https://www.beneficialaifoundation.org/)). We have long advocated
for writing writing specifications as contracts in the source code (with our own
`hax_lib`) and are delighted to now start collaborating on that front.

TL;DR: you can now do that!

```rust
use anodized::spec;

#[spec(requires: x != 0, ensures: |output| output <= 11)]
fn foo(x: u8) -> u8 {
    10 / x + 1
}
```

## Why we write specs in Rust

Historically, we developed tools to put specifications and contracts in the Rust
source for technical reasons linked with our F* backend. We developed the
[`hax_lib`](https://github.com/pereq-dev/hax) library for that purpose. It
provides macros to write Rust expressions as preconditions and postconditions
on functions and trait methods.

```rust
#[hax_lib::requires(x <= u8::MAX / 2)]
#[hax_lib::ensures(|result| result == 2 * x)]
fn double(x: u8) -> u8 {
    x + x
}
```

[Open this code snippet in the playground](https://hax-playground.cryspen.com/#lean/f8fe69339b/gist=d580afeaac20c86521d210f963d8ccba)

Those macros are processed by hax and turned into proof obligations on the
backend side. For instance, in Lean, this gives (slightly simplified for the
example):

```lean4
def double.pre (x : Std.U8) : RustM Bool := do
  let i ← core.num.U8.MAX / 2#u8
  ok (x <= i)

def double.post (x : Std.U8) (result : Std.U8) : RustM Bool := do
  let i ← 2#u8 * x
  ok (result = i)

theorem double.spec.proof (x : Std.U8) :
  (double.pre x).holds →
  ⦃ ⌜ True ⌝ ⦄
  double x
  ⦃ ⇓ res => ⌜ (double.post x res).holds ⌝ ⦄ := by sorry
```

After using them on several projects, we adopted this technique as a key aspect
of the *hax style* for proving Rust programs correct. Overall, it has the
following benefits:

- It provides a way to document the developer's intent inside the code.
- It encourages *executable* specifications.
- It serves as an interface between developers and proof engineers in a shared
  language, without requiring backend-specific knowledge (say, Lean).
- It allows for seamless intertwining of specs and code. Existing code can be
  reused in specs, typically for program equivalence (see [this
  example](https://github.com/pereq-dev/hax/blob/c11a456ec29ac39154cd5e98bc5a9dab26496b39/examples/loop_equivalence/src/lib.rs#L33))
  or when some code is *its own spec*.

## Joining efforts for the frontend

We were not the only ones to come to that conclusion, and several tools were
developed for the same purpose of annotating Rust code. The information
contained in such annotations could be useful in more situations than formal
verification: as extra documentation, for generating property-based tests, for
adding runtime checks, etc. The Rust team started an
[effort](https://github.com/rust-lang/rust/issues/128044) to standardize such
contracts, but it is still experimental (nightly only) and a bit restricted for
our needs.

At [SVIL 2026](https://cryspen.com/post/software-verification-in-lean-2026/),
we met with [Máté Kovács](https://www.linkedin.com/in/mate-j-kovacs/), the
developer of [anodized](https://anodized.rs), and started
planning compatibility between hax and anodized. The result is preliminary
support for anodized in hax 0.5! Since version 0.8.0, anodized provides a
hax-specific cfg, `anodized_hax`, under which the anodized macros redirect to
the `hax_lib` macros. hax sets this cfg during extraction.

Thanks to that effort, you can now do that!

```rust
use anodized::spec;

#[spec(requires: x <= u8::MAX / 2, ensures: |res| res == 2 * x)]
fn double(x: u8) -> u8 {
    x + x
}
```

See the [examples](https://github.com/pereq-dev/hax/tree/main/examples/anodized)
in the hax repo.

## Next steps

For now, the support covers preconditions and postconditions on functions,
quantifiers and, with the F\* backend, loop invariants. Specs on inherent impls
and on traits are only partially supported, and postconditions on mutable
arguments are not supported (see [the
documentation](https://github.com/pereq-dev/hax/blob/main/examples/README.md#anodized)
for details, and [#2203](https://github.com/pereq-dev/hax/issues/2203)). Better
support for mutability and *trait-level specs* is coming in the next hax
release.

Ultimately, we plan to have full support of anodized annotations as a frontend
for `hax_lib`. Going even further, there are discussions to have direct
interoperability between [charon](https://github.com/AeneasVerif/charon) and
anodized, which would remove the need for the `hax_lib` annotations altogether
in our lean backend. We welcome this, as it would simplify our [support for
Rust-written specs in
aeneas](https://github.com/pereq-dev/aeneas/blob/dev/fork/patches/hax-specs.md)!
