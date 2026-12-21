module
public import CoreModels

@[expose] public section

/-! # Tests for the array specs

Each spec is used once with a partial-correctness postcondition `⇓?`, which accepts every
failure and divergence, on unconstrained inputs, and once with a total-correctness postcondition
`⇓`, with the facts that rule out a panic in context.

The `clone` instances are abstract. A partial-correctness triple about them allows them to fail
or diverge; a total-correctness one does not. -/

open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM
open Std.Do

set_option linter.deprecated.syntax false

namespace CoreModels.Tests

/-! ## Range indexing -/

example {T : Type} {N : Usize} (a : Std.Array T N) (r : core.ops.range.Range Usize) :
    ⦃ ⌜ True ⌝ ⦄
    core.Array.Insts.CoreOpsIndexIndex.index
      (core.Shared0Slice.Insts.CoreOpsIndexIndexRangeUsizeSlice T) a r
    ⦃ ⇓? r' => ⌜ r'.val.length ≤ N.val ⌝ ⦄ := by
  mvcgen
  omega

example {T : Type} {N : Usize} (a : Std.Array T N) (r : core.ops.range.Range Usize)
    (h0 : r.start.val ≤ r.end.val) (h1 : r.end.val ≤ N.val) :
    ⦃ ⌜ True ⌝ ⦄
    core.Array.Insts.CoreOpsIndexIndex.index
      (core.Shared0Slice.Insts.CoreOpsIndexIndexRangeUsizeSlice T) a r
    ⦃ ⇓ r' => ⌜ r'.val.length = r.end.val - r.start.val ⌝ ⦄ := by
  mvcgen
  · omega
  · omega

/-! ## `clone` -/

example {T : Type} {N : Usize} (inst : core.clone.Clone T) (a : Std.Array T N)
    (hc : ∀ y, ⦃ ⌜ True ⌝ ⦄ inst.clone y ⦃ ⇓? r => ⌜ r = y ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ core.Array.Insts.CoreCloneClone.clone inst a ⦃ ⇓? r => ⌜ r = a ⌝ ⦄ := by
  mvcgen [core.Array.Insts.CoreCloneClone.clone_spec]
  exact hc _ trivial

example {T : Type} {N : Usize} (inst : core.clone.Clone T) (a : Std.Array T N)
    (hc : ∀ y, ⦃ ⌜ True ⌝ ⦄ inst.clone y ⦃ ⇓ r => ⌜ r = y ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ core.Array.Insts.CoreCloneClone.clone inst a ⦃ ⇓ r => ⌜ r = a ⌝ ⦄ := by
  mvcgen [core.Array.Insts.CoreCloneClone.clone_spec]
  exact hc _ trivial

/-! ## `[x; N]` -/

example {T : Type} (N : Usize) (inst : core.clone.Clone T) (x : T)
    (hc : ∀ y, ⦃ ⌜ True ⌝ ⦄ inst.clone y ⦃ ⇓? r => ⌜ r = y ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ core.array.repeat N inst x ⦃ ⇓? r => ⌜ r = Std.Array.repeat N x ⌝ ⦄ := by
  mvcgen [core.array.repeat_spec]
  exact hc _ trivial

example {T : Type} (N : Usize) (inst : core.clone.Clone T) (x : T)
    (hc : ∀ y, ⦃ ⌜ True ⌝ ⦄ inst.clone y ⦃ ⇓ r => ⌜ r = y ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ core.array.repeat N inst x ⦃ ⇓ r => ⌜ r = Std.Array.repeat N x ⌝ ⦄ := by
  mvcgen [core.array.repeat_spec]
  exact hc _ trivial

/-- A partial-correctness goal with a total `clone`: `mvcgen` weakens the `clone` triple and leaves
the identity implication between the two success postconditions. -/
example {T : Type} (N : Usize) (inst : core.clone.Clone T) (x : T)
    (hc : ∀ y, ⦃ ⌜ True ⌝ ⦄ inst.clone y ⦃ ⇓ r => ⌜ r = y ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ core.array.repeat N inst x ⦃ ⇓? r => ⌜ r = Std.Array.repeat N x ⌝ ⦄ := by
  have h := hc
  mvcgen [core.array.repeat_spec, h]
  exact id

end CoreModels.Tests
