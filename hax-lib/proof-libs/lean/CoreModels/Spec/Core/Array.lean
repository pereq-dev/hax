module
public import CoreModels.MissingAeneas
public import CoreModels.Core.Funs
public import CoreModels.Spec.Core.Clone
public import CoreModels.Spec.Core.Slice
public import CoreModels.Spec.RustPrimitives.Slice

@[expose] public section

namespace CoreModels

open Aeneas
open Aeneas.Std hiding namespace core alloc
open Std.Do WP RustM
set_option linter.deprecated.syntax false

open ScalarElab

uscalar @[spec] theorem «%S».Array.eq_spec {N : Std.Usize} {Q}
  (a : Array «%S» N) (b : Array «%S» N) (h : PostCond.ok Q (a.val == b.val)) :
  ⦃ ⌜ True ⌝ ⦄
  core.Array.Insts.CoreCmpPartialEqArray.eq core.«%S».Insts.CoreCmpPartialEq'S a b
  ⦃ Q ⦄ := by
  mvcgen -trivial [core.Array.Insts.CoreCmpPartialEqArray.eq,
    core.Array.Insts.CoreCmpPartialEqArray.eq_loop,
    core.Array.Insts.CoreCmpPartialEqArray.eq_loop.body, rust_primitives.slice.array_index,
    core.«%S».Insts.CoreCmpPartialEq'S]
  case vc1.γ => exact Nat
  case vc4.termination => exact fun i => N.val - i.val
  case vc3.rel => exact (· < ·)
  case vc5.hwf => exact wellFounded_lt
  case vc2.inv => exact fun i => a.val.take i.val = b.val.take i.val
  case vc7.hQ =>
    constructor
    · simp_all [@List.take_add, @List.take_one, -List.take_append_getElem]
    · grind
  case vc9.hQ => convert h; grind
  case vc12.hQ => convert h; grind [List.take_eq_self_iff, List.Vector.length_val]
  all_goals grind

iscalar @[spec] theorem «%S».Array.eq_spec {N : Std.Usize} {Q}
  (a : Array «%S» N) (b : Array «%S» N) (h : PostCond.ok Q (a.val == b.val)) :
  ⦃ ⌜ True ⌝ ⦄
  core.Array.Insts.CoreCmpPartialEqArray.eq core.«%S».Insts.CoreCmpPartialEq'S a b
  ⦃ Q ⦄ := by
  mvcgen -trivial [core.Array.Insts.CoreCmpPartialEqArray.eq,
    core.Array.Insts.CoreCmpPartialEqArray.eq_loop,
    core.Array.Insts.CoreCmpPartialEqArray.eq_loop.body, rust_primitives.slice.array_index,
    core.«%S».Insts.CoreCmpPartialEq'S]
  case vc1.γ => exact Nat
  case vc4.termination => exact fun i => N.val - i.val
  case vc3.rel => exact (· < ·)
  case vc5.hwf => exact wellFounded_lt
  case vc2.inv => exact fun i => a.val.take i.val = b.val.take i.val
  case vc7.hQ =>
    constructor
    · simp_all [@List.take_add, @List.take_one, -List.take_append_getElem]
    · grind
  case vc9.hQ => convert h; grind
  case vc12.hQ => convert h; grind [List.take_eq_self_iff, List.Vector.length_val]
  all_goals grind

@[spec] theorem Bool.Array.eq_spec {N : Std.Usize} {Q}
  (a : Array Bool N) (b : Array Bool N) (h : PostCond.ok Q (a.val == b.val)) :
  ⦃ ⌜ True ⌝ ⦄
  core.Array.Insts.CoreCmpPartialEqArray.eq core.Bool.Insts.CoreCmpPartialEqBool a b
  ⦃ Q ⦄ := by
  mvcgen -trivial [core.Array.Insts.CoreCmpPartialEqArray.eq,
    core.Array.Insts.CoreCmpPartialEqArray.eq_loop,
    core.Array.Insts.CoreCmpPartialEqArray.eq_loop.body, rust_primitives.slice.array_index,
    core.Bool.Insts.CoreCmpPartialEqBool]
  case vc1.γ => exact Nat
  case vc4.termination => exact fun i => N.val - i.val
  case vc3.rel => exact (· < ·)
  case vc5.hwf => exact wellFounded_lt
  case vc2.inv => exact fun i => a.val.take i.val = b.val.take i.val
  case vc7.hQ =>
    constructor
    · simp_all [@List.take_add, @List.take_one, -List.take_append_getElem]
    · grind
  case vc9.hQ => convert h; grind
  case vc12.hQ => convert h; grind [List.take_eq_self_iff, List.Vector.length_val]
  all_goals grind

/-- `&arr[r]` for a range `r` returns the elements of `arr` from `r.start` to `r.end`, and panics
when the range is reversed or ends past `arr`. -/
@[spec]
theorem Array.index_range_spec
      {T : Type} {N : Std.Usize} {Q : PostCond (Slice T) RustM.postShape} (arr : Std.Array T N)
      (r : core.ops.range.Range Std.Usize)
      (hok : r.start.val ≤ r.end.val → r.end.val ≤ N.val →
        ∀ r' : Slice T, r'.val = arr.val.slice r.start.val r.end.val ∧
          r'.val.length + r.start.val = r.end.val → PostCond.ok Q r')
      (hfail : r.start.val > r.end.val ∨ r.end.val > N.val → PostCond.fail Q .panic) :
    ⦃ ⌜ True ⌝ ⦄
    core.Array.Insts.CoreOpsIndexIndex.index
      (core.Shared0Slice.Insts.CoreOpsIndexIndexRangeUsizeSlice T)
      arr r
    ⦃ Q ⦄ := by
  have hlen := arr.property
  mvcgen [core.Array.Insts.CoreOpsIndexIndex.index, core.array.Array.as_slice,
      rust_primitives.slice.array_as_slice]
  · rename_i h0 h1 r' hr'
    simp only [Array.to_slice, Slice.from_val] at h1 hr'
    exact hok h0 (by omega) r' hr'.1 (by omega)
  · rename_i h
    simp only [Array.to_slice, Slice.from_val] at h
    exact hfail (by omega)

attribute [spec] core.array.from_fn core.Array.Insts.CoreCmpPartialEqArray.ne

/-! ## `clone` -/

/-- Cloning an array clones each element; when `clone` returns its argument, the array is
returned unchanged. -/
theorem core.Array.Insts.CoreCloneClone.clone_spec {T : Type} {N : Std.Usize}
    {Q : PostCond (Array T N) RustM.postShape}
    (inst : core.clone.Clone T)
    (hclone : ∀ x, ⦃ ⌜ True ⌝ ⦄ inst.clone x ⦃ (fun r => ⌜ r = x ⌝, Q.2) ⦄) (arr : Array T N)
    (hok : PostCond.ok Q arr) :
    ⦃ ⌜ True ⌝ ⦄ core.Array.Insts.CoreCloneClone.clone inst arr ⦃ Q ⦄ := by
  mvcgen [core.Array.Insts.CoreCloneClone.clone, core.array.Array.map,
    core.array.CloneArray.clone.closure.Insts.CoreOpsFunctionFnMutTupleTT.call_mut, hclone]
  rename_i res h
  suffices hres : res = arr by rw [hres]; exact hok
  apply Aeneas.Std.Array.ext
  apply List.ext_getElem (by rw [res.property, arr.property])
  intro i h1 h2
  apply triple_in_hypothesis _ (h i (by have := arr.property; omega))
  mvcgen [core.array.CloneArray.clone.closure.Insts.CoreOpsFunctionFnMutTupleTT.call_mut, hclone]
  intro h'
  rwa [← h']

/-! Cloning an array of integers or `bool`s returns the same array. -/

uscalar @[spec] theorem core.Array.Insts.CoreCloneClone.«%S».clone_spec {N : Std.Usize}
    (arr : Array «%S» N) :
    ⦃ ⌜ True ⌝ ⦄
    core.Array.Insts.CoreCloneClone.clone core.«%S».Insts.CoreCloneClone arr
    ⦃ ⇓ r => ⌜ r = arr ⌝ ⦄ :=
  core.Array.Insts.CoreCloneClone.clone_spec (Q := ⇓ r => ⌜ r = arr ⌝) core.«%S».Insts.CoreCloneClone
    (fun x => by mvcgen [core.«%S».Insts.CoreCloneClone.clone]) arr rfl

iscalar @[spec] theorem core.Array.Insts.CoreCloneClone.«%S».clone_spec {N : Std.Usize}
    (arr : Array «%S» N) :
    ⦃ ⌜ True ⌝ ⦄
    core.Array.Insts.CoreCloneClone.clone core.«%S».Insts.CoreCloneClone arr
    ⦃ ⇓ r => ⌜ r = arr ⌝ ⦄ :=
  core.Array.Insts.CoreCloneClone.clone_spec (Q := ⇓ r => ⌜ r = arr ⌝) core.«%S».Insts.CoreCloneClone
    (fun x => by mvcgen [core.«%S».Insts.CoreCloneClone.clone]) arr rfl

@[spec] theorem core.Array.Insts.CoreCloneClone.Bool.clone_spec {N : Std.Usize}
    (arr : Array Bool N) :
    ⦃ ⌜ True ⌝ ⦄
    core.Array.Insts.CoreCloneClone.clone core.Bool.Insts.CoreCloneClone arr
    ⦃ ⇓ r => ⌜ r = arr ⌝ ⦄ :=
  core.Array.Insts.CoreCloneClone.clone_spec (Q := ⇓ r => ⌜ r = arr ⌝) core.Bool.Insts.CoreCloneClone
    (fun x => by mvcgen [core.Bool.Insts.CoreCloneClone.clone]) arr rfl


/-! ## `repeat` -/

/-- `seq_create` returns `n` copies of `x` when `clone` returns its argument, and fails or diverges
as `clone` does. -/
private theorem seq_create_spec {T : Type} {Q : PostCond (rust_primitives.sequence.Seq T) RustM.postShape}
    (inst : core.clone.Clone T)
    (hclone : ∀ y, ⦃ ⌜ True ⌝ ⦄ inst.clone y ⦃ (fun r => ⌜ r = y ⌝, Q.2) ⦄) (x : T) (n : Std.Usize)
    (hok : ∀ s : rust_primitives.sequence.Seq T, s.val = List.replicate n.val x → PostCond.ok Q s) :
    ⦃ ⌜ True ⌝ ⦄
    rust_primitives.sequence.seq_create inst x n
    ⦃ Q ⦄ := by
  -- Cloning `n - 1` copies returns them, or fails or diverges as `Q.2` allows.
  obtain ⟨hres, hcfail, hcdiv⟩ :=
    triple_cases (mapM_clone_spec (Q := (fun r => ⌜ r = List.replicate (n.val - 1) x ⌝, Q.2))
      inst hclone (List.replicate (n.val - 1) x) rfl)
  mvcgen [rust_primitives.sequence.seq_create]
  case vc1.isTrue =>
    -- `n = 0`: the empty sequence.
    exact RustM.ok_spec (hok _ (by simp [‹n.val = 0›, Slice.new_val])) trivial
  case vc2.isFalse.h_1.isTrue =>
    -- `n - 1` clones followed by `x` itself.
    rename_i cloned hm combined _
    obtain rfl := hres cloned hm
    refine RustM.ok_spec (hok _ ?_) trivial
    simp only [combined, Slice.from_val, ← List.replicate_succ']
    congr 1
    omega
  case vc3.hQ =>
    -- `n` copies fit in a `usize`.
    rename_i cloned hm combined hlen
    obtain rfl := hres cloned hm
    simp only [combined] at hlen
    exact absurd (by simp; scalar_tac) hlen
  case vc4.hQ => exact hcfail _ _ ‹_›
  case vc5.hQ => exact hcdiv ‹_›

/-- The closure of `array::repeat` hands out the first of the remaining copies. -/
private theorem repeat_call_mut_spec {T : Type} (N : Std.Usize) (inst : core.clone.Clone T)
    (x : T) (k : Nat) (hk : k < N.val) (c : core.array.repeat.closure T N)
    (hc : c.val = List.replicate (N.val - k) x) (i : Std.Usize) :
    ⦃ ⌜ True ⌝ ⦄
    core.array.repeat.closure.Insts.CoreOpsFunctionFnMutTupleUsizeT.call_mut inst c i
    ⦃ ⇓ r => ⌜ r.1 = x ∧ r.2.val = List.replicate (N.val - (k + 1)) x ⌝ ⦄ := by
  mvcgen [core.array.repeat.closure.Insts.CoreOpsFunctionFnMutTupleUsizeT.call_mut,
    rust_primitives.sequence.seq_remove]
  · -- Removing the first copy leaves one copy fewer.
    simp [hc, Slice.from_val, List.drop_replicate]
    omega
  · -- `k < N`, so there is a copy left to remove.
    rename_i hempty
    exact absurd (by simp [hc]; omega) hempty

/-- `[x; N]` holds `N` copies of `x` when `clone` returns its argument. -/
theorem core.array.repeat_spec {T : Type} (N : Std.Usize) {Q : PostCond (Array T N) RustM.postShape}
    (inst : core.clone.Clone T)
    (hclone : ∀ y, ⦃ ⌜ True ⌝ ⦄ inst.clone y ⦃ (fun r => ⌜ r = y ⌝, Q.2) ⦄) (x : T)
    (hok : PostCond.ok Q (Array.repeat N x)) :
    ⦃ ⌜ True ⌝ ⦄ core.array.repeat N inst x ⦃ Q ⦄ := by
  have hfrom : ∀ s : rust_primitives.sequence.Seq T, s.val = List.replicate N.val x →
      ⦃ ⌜ True ⌝ ⦄
      rust_primitives.slice.array_from_fn N
        (core.array.repeat.closure.Insts.CoreOpsFunctionFnMutTupleUsizeT N inst) s
      ⦃ Q ⦄ := fun s hs =>
    rust_primitives.slice.array_from_fn_inv_spec N _
      (fun k c => c.val = List.replicate (N.val - k) x) (fun _ y => y = x) s (by simpa using hs)
      (fun k hk c hc => by
        have h := repeat_call_mut_spec N inst x k hk c hc ⟨BitVec.ofNat _ k⟩
        mvcgen [h]
        exact fun h1 h2 => ⟨h1, h2⟩)
      (fun a h => by
        -- Every element is `x`.
        have ha : a = Array.repeat N x := by
          apply Aeneas.Std.Array.ext
          apply List.ext_getElem (by rw [a.property, Array.repeat_val, List.length_replicate])
          intro i h1 _
          rw [h i (by rw [a.property] at h1; exact h1)]
          simp [Array.repeat_val]
        rw [ha]
        exact hok)
  mvcgen [core.array.repeat, -rust_primitives.sequence.seq_create,
    -rust_primitives.slice.array_from_fn_spec, seq_create_spec, hfrom]
  exact hclone _ trivial

uscalar @[spec] theorem core.array.«%S».repeat_spec (N : Std.Usize) (x : «%S») :
    ⦃ ⌜ True ⌝ ⦄
    core.array.repeat N core.«%S».Insts.CoreCloneClone x
    ⦃ ⇓ r => ⌜ r = Array.repeat N x ⌝ ⦄ :=
  core.array.repeat_spec N (Q := ⇓ r => ⌜ r = Array.repeat N x ⌝) core.«%S».Insts.CoreCloneClone
    (fun _ => by mvcgen [core.«%S».Insts.CoreCloneClone.clone]) x rfl

iscalar @[spec] theorem core.array.«%S».repeat_spec (N : Std.Usize) (x : «%S») :
    ⦃ ⌜ True ⌝ ⦄
    core.array.repeat N core.«%S».Insts.CoreCloneClone x
    ⦃ ⇓ r => ⌜ r = Array.repeat N x ⌝ ⦄ :=
  core.array.repeat_spec N (Q := ⇓ r => ⌜ r = Array.repeat N x ⌝) core.«%S».Insts.CoreCloneClone
    (fun _ => by mvcgen [core.«%S».Insts.CoreCloneClone.clone]) x rfl

@[spec] theorem core.array.Bool.repeat_spec (N : Std.Usize) (x : Bool) :
    ⦃ ⌜ True ⌝ ⦄
    core.array.repeat N core.Bool.Insts.CoreCloneClone x
    ⦃ ⇓ r => ⌜ r = Array.repeat N x ⌝ ⦄ :=
  core.array.repeat_spec N (Q := ⇓ r => ⌜ r = Array.repeat N x ⌝) core.Bool.Insts.CoreCloneClone
    (fun _ => by mvcgen [core.Bool.Insts.CoreCloneClone.clone]) x rfl

end CoreModels
