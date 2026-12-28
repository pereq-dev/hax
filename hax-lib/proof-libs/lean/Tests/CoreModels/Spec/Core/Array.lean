module
public import CoreModels

@[expose] public section

/-! # Tests for the array specs

Each spec is used once with a partial-correctness postcondition `⊤`, which accepts every
failure and divergence, on unconstrained inputs, and once with a total-correctness postcondition,
with the facts that rule out a panic in context.

The `clone` instances are abstract. A partial-correctness triple about them allows them to fail
or diverge; a total-correctness one does not. -/

open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM
open _root_.Std.WP

set_option experimental.vcgen true

namespace CoreModels.Tests

/-! ## Range indexing -/

example {T : Type} {N : Usize} (a : Std.Array T N) (r : core.ops.range.Range Usize) :
    ⦃ True ⦄
    core.Array.Insts.CoreOpsIndexIndex.index
      (core.Shared0Slice.Insts.CoreOpsIndexIndexRangeUsizeSlice T) a r
    ⦃ fun r' => r'.val.length ≤ N.val; ⊤ ⦄ := by
  vcgen
  · omega
  · simp

example {T : Type} {N : Usize} (a : Std.Array T N) (r : core.ops.range.Range Usize)
    (h0 : r.start.val ≤ r.end.val) (h1 : r.end.val ≤ N.val) :
    ⦃ True ⦄
    core.Array.Insts.CoreOpsIndexIndex.index
      (core.Shared0Slice.Insts.CoreOpsIndexIndexRangeUsizeSlice T) a r
    ⦃ fun r' => r'.val.length = r.end.val - r.start.val ⦄ := by
  vcgen
  · omega
  · omega

/-! ## `clone` -/

example {T : Type} {N : Usize} (inst : core.clone.Clone T) (a : Std.Array T N)
    (hc : ∀ y, ⦃ True ⦄ inst.clone y ⦃ fun r => r = y; ⊤ ⦄) :
    ⦃ True ⦄ core.Array.Insts.CoreCloneClone.clone inst a ⦃ fun r => r = a; ⊤ ⦄ := by
  vcgen [core.Array.Insts.CoreCloneClone.clone_spec]

example {T : Type} {N : Usize} (inst : core.clone.Clone T) (a : Std.Array T N)
    (hc : ∀ y, ⦃ True ⦄ inst.clone y ⦃ fun r => r = y ⦄) :
    ⦃ True ⦄ core.Array.Insts.CoreCloneClone.clone inst a ⦃ fun r => r = a ⦄ := by
  vcgen [core.Array.Insts.CoreCloneClone.clone_spec]

/-! ## `[x; N]` -/

example {T : Type} (N : Usize) (inst : core.clone.Clone T) (x : T)
    (hc : ∀ y, ⦃ True ⦄ inst.clone y ⦃ fun r => r = y; ⊤ ⦄) :
    ⦃ True ⦄ core.array.repeat N inst x ⦃ fun r => r = Std.Array.repeat N x; ⊤ ⦄ := by
  vcgen [core.array.repeat_spec]

example {T : Type} (N : Usize) (inst : core.clone.Clone T) (x : T)
    (hc : ∀ y, ⦃ True ⦄ inst.clone y ⦃ fun r => r = y ⦄) :
    ⦃ True ⦄ core.array.repeat N inst x ⦃ fun r => r = Std.Array.repeat N x ⦄ := by
  vcgen [core.array.repeat_spec]

/-- A partial-correctness goal with a total `clone`: `vcgen` weakens the `clone` triple. -/
example {T : Type} (N : Usize) (inst : core.clone.Clone T) (x : T)
    (hc : ∀ y, ⦃ True ⦄ inst.clone y ⦃ fun r => r = y ⦄) :
    ⦃ True ⦄ core.array.repeat N inst x ⦃ fun r => r = Std.Array.repeat N x; ⊤ ⦄ := by
  vcgen [core.array.repeat_spec]

end CoreModels.Tests
