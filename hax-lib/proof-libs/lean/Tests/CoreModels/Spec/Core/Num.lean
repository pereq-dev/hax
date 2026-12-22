module
public import CoreModels

@[expose] public section

/-! # Tests for the `core::num` specs

Each spec is used once with a partial-correctness postcondition `⇓?`, which accepts every
failure and divergence, on unconstrained inputs, and once with a total-correctness postcondition
`⇓`, with the facts that rule out a panic in context. -/

open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM
open Std.Do

set_option linter.deprecated.syntax false

namespace CoreModels.Tests

/-! ## `rem_euclid` -/

example (x y : U32) :
    ⦃ ⌜ True ⌝ ⦄ core.num.U32.rem_euclid x y ⦃ ⇓? r => ⌜ r.val < y.val ⌝ ⦄ := by
  mvcgen
  rename_i hy r hr
  rw [hr]
  exact Nat.mod_lt _ (Nat.pos_of_ne_zero hy)

example (x y : I32) :
    ⦃ ⌜ True ⌝ ⦄ core.num.I32.rem_euclid x y ⦃ ⇓? r => ⌜ 0 ≤ r.val ⌝ ⦄ := by
  mvcgen
  rename_i hy _ r hr
  rw [hr]
  exact Int.emod_nonneg _ hy

example (x y : U32) (hy : y.val ≠ 0) :
    ⦃ ⌜ True ⌝ ⦄ core.num.U32.rem_euclid x y ⦃ ⇓ r => ⌜ r.val < y.val ⌝ ⦄ := by
  mvcgen
  rename_i r hr
  rw [hr]
  exact Nat.mod_lt _ (Nat.pos_of_ne_zero hy)

example (x y : I32) (hy : y.val ≠ 0) (hov : ¬ (x.val = I32.min ∧ y.val = -1)) :
    ⦃ ⌜ True ⌝ ⦄ core.num.I32.rem_euclid x y ⦃ ⇓ r => ⌜ 0 ≤ r.val ⌝ ⦄ := by
  mvcgen
  rename_i r hr
  rw [hr]
  exact Int.emod_nonneg _ hy

end CoreModels.Tests
