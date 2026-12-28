module
public import Aeneas

@[expose] public section

/-!
# Missing Aeneas

Material that Aeneas's Lean backend does not (yet) provide but that the models in
`CoreModels` need.

-/

namespace Aeneas.Std.ScalarElab

open Lean

/-! ## `%ToLowerCase`: working around a missing lowercase keyword in Aeneas

Aeneas's `ScalarElab` substitution keywords in `uscalar`/`iscalar` blocks
(`«%S»` for a whole name component, `'S` for a substring of one) always
insert the *capitalised* scalar name: `U8`, `Usize`, `I128`, `Isize`.
That is right for Aeneas's own lemmas, which live in the `U8`/`I8` namespaces, but
it cannot name a model extracted from Rust: those follow the Rust item names, and Rust
spells the scalar types in lowercase (`pow_u8`, `pow_usize`). So there is no way to refer to
such a model from inside a `uscalar`/`iscalar` block. -/

/-- `%ToLowerCase x` lowercases the last component of the identifier `x`.

Combine it with Aeneas's `'S` keyword to name a lowercase-spelled model from inside a
`uscalar`/`iscalar` block:

```
uscalar theorem «%S».pow_spec (x : «%S») (n : U32) :
    partialSpec ((%ToLowerCase rust_primitives.arithmetic.«pow_'S») x n) … := …
```

`'S` expands `pow_'S` to `pow_U8`, and `%ToLowerCase` lowercases it to `pow_u8`. The result
is a plain identifier, so it is resolved against the enclosing namespace as usual. -/
scoped syntax:max (name := toLowerCaseIdent) "%ToLowerCase" ident : term

macro_rules
  | `(%ToLowerCase $x:ident) =>
    match x.getId with
    | .str pre last => return mkIdent (.str pre last.toLower)
    | n => Macro.throwError s!"'%ToLowerCase' expects an identifier with a named last \
                              component, got '{n}'"

end Aeneas.Std.ScalarElab

namespace Aeneas.Std

open _root_.Std.WP

/-- `triple_with_self` for a triple with an arbitrary exception postcondition `E`: on success,
the postcondition also records that `x` returns the value. -/
theorem triple_with_self_framed {α : Type u} {x : RustM α} {P : α → Prop} {E : RustM.EPosts}
    (h : ⦃ True ⦄ x ⦃ fun r => P r; E ⦄) :
    ⦃ True ⦄ x ⦃ fun r => P r ∧ ⦃ True ⦄ x ⦃ fun r' => r' = r ⦄; E ⦄ := by
  cases x using RustM.wp_cases <;> simp_all [RustM.triple_iff_wp]

/-- What a triple with exception postcondition `E` says about each arm of a match on `x.match`: a
value satisfies `P`, and a failure or divergence is accepted by `E`. The facts take the form of the
hypotheses `vcgen` introduces for the arms of a model that matches on `x.match`. -/
theorem triple_cases {α : Type u} {x : RustM α} {P : α → Prop} {E : RustM.EPosts}
    (h : ⦃ True ⦄ x ⦃ fun r => P r; E ⦄) :
    (∀ a, x.match = .ok a → P a) ∧
    (∀ e k, x.match = .vis (.fail e) k → RustM.mayFail e E) ∧
    (x.match = .div → RustM.mayDiverge E) := by
  cases x using RustM.wp_cases <;> simp_all [RustM.triple_iff_wp]

end Aeneas.Std
