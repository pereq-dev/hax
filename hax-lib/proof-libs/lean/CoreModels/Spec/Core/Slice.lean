module
public import CoreModels.MissingAeneas
public import CoreModels.Core.Funs
public import CoreModels.Spec.Core.Clone

@[expose] public section

namespace CoreModels

open Aeneas
open Aeneas.Std hiding namespace core alloc
open _root_.Std.WP WP RustM

set_option experimental.vcgen true

open ScalarElab

attribute [spec]
  CoreModels.core.slice.Slice.len

/-- `&s[r]` for a range `r` returns the elements of `s` from `r.start` to `r.end`, and panics when
the range is reversed or ends past `s`. -/
@[spec]
theorem core.Shared0Slice.Insts.CoreOpsIndexIndexRangeUsizeSlice.index_spec
    {T : Type} {Q : Slice T → Prop} {E : RustM.EPosts} (s : Slice T)
    (r : core.ops.range.Range Std.Usize)
    (hok : r.start.val ≤ r.end.val → r.end.val ≤ s.val.length →
      ∀ r' : Slice T, r'.val = s.val.slice r.start.val r.end.val ∧
        r.start.val + r'.val.length = r.end.val → Q r')
    (hfail : r.start.val > r.end.val ∨ r.end.val > s.val.length → RustM.mayFail .panic E) :
    ⦃ True ⦄
    core.Shared0Slice.Insts.CoreOpsIndexIndexRangeUsizeSlice.index s r
    ⦃ Q; E ⦄ := by
  vcgen [core.Shared0Slice.Insts.CoreOpsIndexIndexRangeUsizeSlice.index,
    rust_primitives.slice.slice_slice, -Slice.subslice_spec.vcgen_spec, Slice.subslice]
  · rename_i h
    obtain ⟨h0, h1⟩ := h
    exact hok h0 h1 _ ⟨by simp [Slice.from_val], by grind⟩
  · rename_i h
    dsimp only at h
    exact hfail (by omega)

/-! ## `copy_from_slice` -/

/-- `s.copy_from_slice(src)` returns `src` when `clone` returns its argument, and panics when the
lengths differ. -/
theorem core.slice.Slice.copy_from_slice_spec {T : Type} {Q : Slice T → Prop} {E : RustM.EPosts}
    (inst : core.marker.Copy T)
    (hclone : ∀ y, ⦃ True ⦄ inst.cloneCloneInst.clone y ⦃ fun r => r = y; E ⦄)
    (s src : Slice T)
    (hok : s.val.length = src.val.length → Q src)
    (hfail : s.val.length ≠ src.val.length → RustM.mayFail .panic E) :
    ⦃ True ⦄
    core.slice.Slice.copy_from_slice inst s src
    ⦃ Q; E ⦄ := by
  -- Cloning `src` returns `src`, or fails or diverges as `E` allows.
  obtain ⟨hres, hcfail, hcdiv⟩ :=
    triple_cases (mapM_clone_spec (Q := fun r => r = src.val) (E := E) _ hclone src.val rfl)
  vcgen [core.slice.Slice.copy_from_slice, rust_primitives.slice.slice_clone_from_slice]
  case vc1 =>
    rename_i hlen cloned h
    obtain rfl := hres cloned h
    simpa [Slice.eq_iff, Slice.from_val] using hok (by simpa [Slice.length] using hlen)
  case vc2 => exact hcfail _ _ ‹_›
  case vc3 => exact hcdiv ‹_›
  case vc4 => exact hfail (by simpa [Slice.length] using ‹_›)

uscalar @[spec] theorem core.slice.Slice.«%S».copy_from_slice_spec
    {Q : Slice «%S» → Prop} {E : RustM.EPosts} (s src : Slice «%S»)
    (hok : s.val.length = src.val.length → Q src)
    (hfail : s.val.length ≠ src.val.length → RustM.mayFail .panic E) :
    ⦃ True ⦄
    core.slice.Slice.copy_from_slice core.«%S».Insts.CoreMarkerCopy s src
    ⦃ Q; E ⦄ :=
  core.slice.Slice.copy_from_slice_spec _
    (fun _ => by vcgen [core.clone.Clone.clone, core.«%S».Insts.CoreMarkerCopy,
      core.«%S».Insts.CoreCloneClone.clone])
    s src hok hfail

iscalar @[spec] theorem core.slice.Slice.«%S».copy_from_slice_spec
    {Q : Slice «%S» → Prop} {E : RustM.EPosts} (s src : Slice «%S»)
    (hok : s.val.length = src.val.length → Q src)
    (hfail : s.val.length ≠ src.val.length → RustM.mayFail .panic E) :
    ⦃ True ⦄
    core.slice.Slice.copy_from_slice core.«%S».Insts.CoreMarkerCopy s src
    ⦃ Q; E ⦄ :=
  core.slice.Slice.copy_from_slice_spec _
    (fun _ => by vcgen [core.clone.Clone.clone, core.«%S».Insts.CoreMarkerCopy,
      core.«%S».Insts.CoreCloneClone.clone])
    s src hok hfail

end CoreModels
