module
public import CoreModels

@[expose] public section

/-! # Tests for the slice specs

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

example {T : Type} (s : Slice T) (r : core.ops.range.Range Usize) :
    ⦃ True ⦄
    core.Shared0Slice.Insts.CoreOpsIndexIndexRangeUsizeSlice.index s r
    ⦃ fun r' => r'.val.length ≤ s.val.length; ⊤ ⦄ := by
  vcgen
  · omega
  · simp

example {T : Type} (s : Slice T) (r : core.ops.range.Range Usize)
    (h0 : r.start.val ≤ r.end.val) (h1 : r.end.val ≤ s.val.length) :
    ⦃ True ⦄
    core.Shared0Slice.Insts.CoreOpsIndexIndexRangeUsizeSlice.index s r
    ⦃ fun r' => r'.val.length = r.end.val - r.start.val ⦄ := by
  vcgen
  · omega
  · omega

/-! ## `copy_from_slice` -/

example (s src : Slice U8) :
    ⦃ True ⦄ core.slice.Slice.copy_from_slice core.U8.Insts.CoreMarkerCopy s src
    ⦃ fun r => r = src; ⊤ ⦄ := by
  vcgen
  simp

example (s src : Slice U8) (h : s.val.length = src.val.length) :
    ⦃ True ⦄ core.slice.Slice.copy_from_slice core.U8.Insts.CoreMarkerCopy s src
    ⦃ fun r => r = src ⦄ := by
  vcgen
  contradiction

example {T : Type} (inst : core.marker.Copy T) (s src : Slice T)
    (hc : ∀ y, ⦃ True ⦄ inst.cloneCloneInst.clone y ⦃ fun r => r = y; ⊤ ⦄) :
    ⦃ True ⦄ core.slice.Slice.copy_from_slice inst s src ⦃ fun r => r = src; ⊤ ⦄ := by
  vcgen [core.slice.Slice.copy_from_slice_spec]
  simp

example {T : Type} (inst : core.marker.Copy T) (s src : Slice T)
    (hc : ∀ y, ⦃ True ⦄ inst.cloneCloneInst.clone y ⦃ fun r => r = y ⦄)
    (h : s.val.length = src.val.length) :
    ⦃ True ⦄ core.slice.Slice.copy_from_slice inst s src ⦃ fun r => r = src ⦄ := by
  vcgen [core.slice.Slice.copy_from_slice_spec]
  contradiction

end CoreModels.Tests
