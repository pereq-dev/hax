module
public import CoreModels

@[expose] public section

/-! # Tests for the `core::num` specs

Each spec is used once with a partial-correctness postcondition `⊤`, which accepts every
failure and divergence, on unconstrained inputs, and once with a total-correctness postcondition,
with the facts that rule out a panic in context. -/

open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM
open _root_.Std.WP

set_option experimental.vcgen true

namespace CoreModels.Tests

/-! ## `rem_euclid` -/

example (x y : U32) :
    ⦃ True ⦄ core.num.U32.rem_euclid x y ⦃ fun r => r.val < y.val; ⊤ ⦄ := by
  vcgen
  · rename_i hy r hr
    rw [hr]
    exact Nat.mod_lt _ (Nat.pos_of_ne_zero hy)
  · simp

example (x y : I32) :
    ⦃ True ⦄ core.num.I32.rem_euclid x y ⦃ fun r => 0 ≤ r.val; ⊤ ⦄ := by
  vcgen
  · rename_i hy _ r hr
    rw [hr]
    exact Int.emod_nonneg _ hy
  all_goals simp

example (x y : U32) (hy : y.val ≠ 0) :
    ⦃ True ⦄ core.num.U32.rem_euclid x y ⦃ fun r => r.val < y.val ⦄ := by
  vcgen
  · rename_i r hr
    rw [hr]
    exact Nat.mod_lt _ (Nat.pos_of_ne_zero hy)
  · contradiction

example (x y : I32) (hy : y.val ≠ 0) (hov : ¬ (x.val = I32.min ∧ y.val = -1)) :
    ⦃ True ⦄ core.num.I32.rem_euclid x y ⦃ fun r => 0 ≤ r.val ⦄ := by
  vcgen
  · rename_i r hr
    rw [hr]
    exact Int.emod_nonneg _ hy
  all_goals contradiction

end CoreModels.Tests
