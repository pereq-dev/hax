module
public import CoreModels.Core.Funs
public import CoreModels.MissingAeneas

@[expose] public section

/-! # Specs for `rust_primitives::slice` -/

namespace CoreModels

open Aeneas
open Aeneas.Std hiding namespace core alloc
open _root_.Std.WP WP RustM

set_option experimental.vcgen true


/-! ## `array_from_fn` -/

@[spec]
theorem rust_primitives.slice.array_from_fn_go_spec
    {T F : Type} {Q : List T × F → Prop} {E : RustM.EPosts}
    (inst : core.ops.function.FnMut F Std.Usize T) (c : F) (n : Nat)
    (hpure : ∀ k, k < n → ∀ c', c' = c →
      ⦃ True ⦄ inst.call_mut c' ⟨BitVec.ofNat _ k⟩ ⦃ fun r => r.2 = c; E ⦄)
    (hok : ∀ rl rc, rc = c → (∃ h : rl.length = n, ∀ i, (hi : i < n) →
      ⦃ True ⦄ inst.call_mut c ⟨BitVec.ofNat _ i⟩ ⦃ fun r' => rl[i] = r'.1 ⦄) →
      Q (rl, rc)) :
    ⦃ True ⦄
    rust_primitives.slice.array_from_fn_go inst c n
    ⦃ Q; E ⦄ := by
  induction n generalizing Q with
  | zero =>
    vcgen [rust_primitives.slice.array_from_fn_go]
    exact hok [] c rfl ⟨rfl, fun i hi => absurd hi (by simp)⟩
  | succ n ih =>
    -- Enrich `hpure` so that vcgen's VC still contains the fact that the value came from
    -- `call_mut`:
    have hpure' := fun k hk c' hc' => triple_with_self_framed (hpure k hk c' hc')
    vcgen [rust_primitives.slice.array_from_fn_go, ih, hpure']
    case vc1 => exact ‹_ ∧ _›.1
    case vc2 | vc5 => omega
    case vc3 | vc6 => assumption
    case vc4 =>
      rename_i rl rc hrc hrec _ _ hcall
      obtain ⟨hlen, hpost⟩ := hrec
      obtain ⟨hr2, hself⟩ := hcall
      subst hrc
      refine hok _ _ hr2 ⟨by simp [hlen], ?_⟩
      intro i hi
      rcases Nat.lt_succ_iff_lt_or_eq.mp hi with hlt | heq
      · -- `i < n`: the `i`-th element comes from the recursion.
        have hp := hpost i hlt
        vcgen [hp]
        grind
      · -- `i = n`: the last element is `r.1`, pinned by `hself`.
        subst heq
        exact triple_iff_exists_ok.2 ⟨_, triple_post_eq_iff_eq.1 hself, by grind⟩

/-- This spec assumes that the closure is not mutated. For a closure whose state changes, use
`array_from_fn_inv_spec`. -/
@[spec]
theorem rust_primitives.slice.array_from_fn_spec
    {T F : Type} (N : Std.Usize) {Q : Array T N → Prop} {E : RustM.EPosts}
    (inst : core.ops.function.FnMut F Std.Usize T) (c : F)
    (hpure : ∀ k : Nat, k < N.val →
      ⦃ True ⦄ inst.call_mut c ⟨BitVec.ofNat _ k⟩ ⦃ fun r => r.2 = c; E ⦄)
    (hok : ∀ a : Array T N, (∀ i : Nat, (hi : i < N.val) →
      ⦃ True ⦄ inst.call_mut c ⟨BitVec.ofNat _ i⟩
        ⦃ fun r => r.1 = a.val[i]'(by have := a.property; omega) ⦄) → Q a) :
    ⦃ True ⦄
    rust_primitives.slice.array_from_fn N inst c
    ⦃ Q; E ⦄ := by
  -- We enrich `hpure` by universally quantifying over the `call_mut` argument instead of fixing
  -- it to `c`:
  have hpure' : ∀ k, k < N.val → ∀ c', c' = c →
      ⦃ True ⦄ inst.call_mut c' ⟨BitVec.ofNat _ k⟩ ⦃ fun r => r.2 = c; E ⦄ :=
    fun k hk c' hc' => by subst hc'; exact hpure k hk
  vcgen [rust_primitives.slice.array_from_fn, hpure']
  case vc1 | vc2 => assumption
  case vc3 =>
    -- then-branch
    rename_i rl rc _ hconj hlen
    obtain ⟨_, hpost⟩ := hconj
    apply hok
    intro i hi
    have hp := hpost i hi
    vcgen [hp]
    grind
  case vc4 =>
    -- else-branch is impossible: the worker's length equals `N`.
    grind

/-- `array_from_fn_go` for a closure whose state changes: `I k c` holds of the state before the
call at index `k`, and `P k` of the element produced there. -/
theorem rust_primitives.slice.array_from_fn_go_inv_spec
    {T F : Type} {Q : List T × F → Prop} {E : RustM.EPosts}
    (inst : core.ops.function.FnMut F Std.Usize T) (I : Nat → F → Prop) (P : Nat → T → Prop)
    (c : F) (n : Nat) (hc : I 0 c)
    (hstep : ∀ k, k < n → ∀ c', I k c' →
      ⦃ True ⦄ inst.call_mut c' ⟨BitVec.ofNat _ k⟩
        ⦃ fun r => P k r.1 ∧ I (k + 1) r.2; E ⦄)
    (hok : ∀ rl rc, I n rc → (∃ h : rl.length = n, ∀ i, (hi : i < n) → P i rl[i]) →
      Q (rl, rc)) :
    ⦃ True ⦄
    rust_primitives.slice.array_from_fn_go inst c n
    ⦃ Q; E ⦄ := by
  induction n generalizing Q with
  | zero =>
    vcgen [rust_primitives.slice.array_from_fn_go, -rust_primitives.slice.array_from_fn_go_spec]
    exact hok [] c hc ⟨rfl, fun i hi => absurd hi (Nat.not_lt_zero i)⟩
  | succ n ih =>
    vcgen [rust_primitives.slice.array_from_fn_go, -rust_primitives.slice.array_from_fn_go_spec,
      ih, hstep]
    case vc1 | vc4 => omega
    case vc2 | vc5 => assumption
    case vc3 =>
      -- The last call is at index `n`, from the state the recursion left behind.
      rename_i rl rc hI hrec _ _ hcall
      obtain ⟨hlen, hP⟩ := hrec
      dsimp only at *
      refine hok _ _ hcall.2 ⟨by simp [hlen], fun i hi => ?_⟩
      rcases Nat.lt_succ_iff_lt_or_eq.mp hi with hlt | rfl
      · rw [List.getElem_append_left (by omega)]
        exact hP i hlt
      · rw [List.getElem_append_right (by omega)]
        simpa [hlen] using hcall.1

/-- `array::from_fn` for a closure whose state changes. The caller provides an invariant `I` on
the closure's state, indexed by the next index to fill, and a property `P` of the element at each
index; every element of the result then satisfies `P`. -/
theorem rust_primitives.slice.array_from_fn_inv_spec
    {T F : Type} (N : Std.Usize) {Q : Array T N → Prop} {E : RustM.EPosts}
    (inst : core.ops.function.FnMut F Std.Usize T) (I : Nat → F → Prop) (P : Nat → T → Prop)
    (c : F) (hc : I 0 c)
    (hstep : ∀ k, k < N.val → ∀ c', I k c' →
      ⦃ True ⦄ inst.call_mut c' ⟨BitVec.ofNat _ k⟩
        ⦃ fun r => P k r.1 ∧ I (k + 1) r.2; E ⦄)
    (hok : ∀ a : Array T N,
      (∀ i : Nat, (hi : i < N.val) → P i (a.val[i]'(by have := a.property; omega))) →
      Q a) :
    ⦃ True ⦄
    rust_primitives.slice.array_from_fn N inst c
    ⦃ Q; E ⦄ := by
  have hgo := fun {Q'} {E'} =>
    @rust_primitives.slice.array_from_fn_go_inv_spec T F Q' E' inst I P c N.val hc
  vcgen [rust_primitives.slice.array_from_fn, -rust_primitives.slice.array_from_fn_spec,
    -rust_primitives.slice.array_from_fn_go_spec, hgo, hstep]
  case vc1 | vc2 => assumption
  case vc3 =>
    -- The worker returned `N` elements.
    obtain ⟨_, hP⟩ := ‹∃ (_ : _ = N.val), _›
    apply hok
    intro i hi
    simpa [Array.from_val] using hP i hi
  case vc4 =>
    -- The worker cannot return a different number of elements.
    rename_i hlen
    exact absurd ‹∃ (_ : _ = N.val), _›.1 hlen

/-! ## `slice_contains` -/

@[spec]
theorem rust_primitives.slice.slice_contains_go_spec {T : Type}
    {Q : Bool → Prop} {E : RustM.EPosts}
    (inst : core.cmp.PartialEq T T) (x : T) (l : List T)
    (hpure : ∀ y ∈ l, ⦃ True ⦄ inst.eq y x ⦃ fun _ => True; E ⦄)
    (hok : ∀ r : Bool,
      (r = true → ∃ y ∈ l, ⦃ True ⦄ inst.eq y x ⦃ fun b => b = true ⦄) →
      (r = false → ∀ y ∈ l, ⦃ True ⦄ inst.eq y x ⦃ fun b => b = false ⦄) →
      Q r) :
    ⦃ True ⦄
    rust_primitives.slice.slice_contains_go inst x l
    ⦃ Q; E ⦄ := by
  induction l generalizing Q with
  | nil =>
    vcgen [rust_primitives.slice.slice_contains_go]
    exact hok false (by simp) (by simp)
  | cons y ys ih =>
    -- Enrich `hpure` so that vcgen's VC still contains the fact that the value came from
    -- `inst.eq`:
    have hpure' := triple_with_self_framed (hpure y (by simp))
    have hys : ∀ z ∈ ys, ⦃ True ⦄ inst.eq z x ⦃ fun _ => True; E ⦄ :=
      fun z hz => hpure z (List.mem_cons_of_mem _ hz)
    vcgen [rust_primitives.slice.slice_contains_go, hpure', ih]
    case vc1 =>
      -- `inst.eq y x` returned `true`.
      rename_i b hself hb
      subst hb
      exact hok true (fun _ => ⟨y, List.mem_cons_self .., hself.2⟩) (fun h => by cases h)
    case vc2 => exact List.mem_cons_of_mem _ ‹_›
    case vc3 =>
      -- `inst.eq y x` returned `false`, and the recursion decided the rest.
      rename_i b hself hb r htrue hfalse
      have hb : b = false := Bool.eq_false_iff.mpr hb
      subst hb
      refine hok r (fun h => ?_) (fun h z hz => ?_)
      · obtain ⟨z, hz, hzt⟩ := htrue h
        exact ⟨z, List.mem_cons_of_mem _ hz, hzt⟩
      · rcases List.mem_cons.mp hz with rfl | hz
        · exact hself.2
        · exact hfalse h z hz

@[spec]
theorem rust_primitives.slice.slice_contains_spec {T : Type}
    {Q : Bool → Prop} {E : RustM.EPosts}
    (inst : core.cmp.PartialEq T T) (s : Slice T) (x : T)
    (hpure : ∀ y ∈ s.val, ⦃ True ⦄ inst.eq y x ⦃ fun _ => True; E ⦄)
    (hok : ∀ r : Bool,
      (r = true → ∃ y ∈ s.val, ⦃ True ⦄ inst.eq y x ⦃ fun b => b = true ⦄) →
      (r = false → ∀ y ∈ s.val, ⦃ True ⦄ inst.eq y x ⦃ fun b => b = false ⦄) →
      Q r) :
    ⦃ True ⦄
    rust_primitives.slice.slice_contains inst s x
    ⦃ Q; E ⦄ :=
  rust_primitives.slice.slice_contains_go_spec inst x s.val hpure hok

/-! ## `array_map` -/

@[spec]
theorem rust_primitives.slice.array_map_go_spec {T U F : Type}
    {Q : List U → Prop} {E : RustM.EPosts}
    (inst : core.ops.function.Fn F T U) (f : F) (l : List T)
    (hpure : ∀ x ∈ l, ⦃ True ⦄ inst.call f x ⦃ fun _ => True; E ⦄)
    (hok : ∀ rl : List U, (∃ _ : rl.length = l.length, ∀ i, (hi : i < l.length) →
      ⦃ True ⦄ inst.call f l[i] ⦃ fun y => y = rl[i] ⦄) → Q rl) :
    ⦃ True ⦄
    rust_primitives.slice.array_map_go inst f l
    ⦃ Q; E ⦄ := by
  induction l generalizing Q with
  | nil =>
    vcgen [rust_primitives.slice.array_map_go]
    exact hok [] ⟨rfl, fun i hi => absurd hi (by simp)⟩
  | cons x xs ih =>
    -- Enrich `hpure` so that vcgen's VC still contains the fact that the value came from
    -- `inst.call`:
    have hpure' := triple_with_self_framed (hpure x (by simp))
    vcgen [rust_primitives.slice.array_map_go, hpure', ih]
    case vc1 => exact List.mem_cons_of_mem _ ‹_›
    case vc2 =>
      rename_i y hy ys hys
      obtain ⟨hlen, hpost⟩ := hys
      refine hok _ ⟨by simp [hlen], fun i hi => ?_⟩
      rcases i with _ | i
      · simpa using hy.2
      · simpa using hpost i (by simpa using hi)

/-- The fold underlying `array_map`: with a closure that leaves its state alone, the fold builds
`acc` followed by the pointwise images, and fails or diverges as the closure does. -/
private theorem foldlM_map_spec {T U F : Type}
    (inst : core.ops.function.FnMut F T U) (f : F) :
    ∀ (l : List T) (acc : List U) (g : F), g = f → ∀ {Q : List U × F → Prop} {E : RustM.EPosts},
    (∀ x ∈ l, ⦃ True ⦄ inst.call_mut f x ⦃ fun r => r.2 = f; E ⦄) →
    (∀ res : List U × F, res.2 = f → res.1.length = acc.length + l.length →
      (∀ j, j < acc.length → res.1[j]? = acc[j]?) →
      (∀ i, (hi : i < l.length) →
        ∃ y, inst.call_mut f l[i] = ok y ∧ res.1[acc.length + i]? = some y.1) →
      Q res) →
    ⦃ True ⦄
    l.foldlM (fun (s : List U × F) (x : T) => do
        let (v, f') ← inst.call_mut s.2 x
        ok (s.1 ++ [v], f')) (acc, g)
    ⦃ Q; E ⦄ := by
  intro l
  induction l with
  | nil =>
    intro acc g hg Q E _ hok
    subst hg
    exact RustM.ok_spec
      (hok (acc, g) rfl (by simp) (fun j _ => rfl) (fun i hi => absurd hi (by simp)))
  | cons x xs ih =>
    intro acc g hg Q E hpure hok
    subst hg
    have hx := triple_with_self_framed (hpure x (by simp))
    rw [List.foldlM_cons]
    -- `vcgen` matches programs syntactically, so `(acc, g).2` must be reduced.
    dsimp only at ih ⊢
    vcgen [hx, ih, -Std.WP.Spec.foldlM_list]
    case vc1 => exact ‹_ ∧ _›.1
    case vc2 => exact List.mem_cons_of_mem _ ‹_›
    case vc3 =>
      rename_i v f' hr rl rf hres2 hlen hpre hpt
      have hcall : inst.call_mut g x = ok (v, f') := triple_post_eq_iff_eq.1 hr.2
      refine hok _ hres2 (by simp at hlen ⊢; omega) ?_ ?_
      · intro j hj
        rw [hpre j (by simp; omega), List.getElem?_append_left hj]
      · intro i hi
        rcases i with _ | i
        · refine ⟨(v, f'), by simpa using hcall, ?_⟩
          have h := hpre acc.length (by simp)
          simpa using h
        · obtain ⟨y', hy', hidx⟩ := hpt i (by simpa using hi)
          refine ⟨y', by simpa using hy', ?_⟩
          have hshift : acc.length + (i + 1) = (acc ++ [v]).length + i := by simp; omega
          rw [hshift]; exact hidx

@[spec]
theorem rust_primitives.slice.array_map_spec {T U F : Type} {N : Std.Usize}
    {Q : Array U N → Prop} {E : RustM.EPosts}
    (inst : core.ops.function.FnMut F T U) (a : Array T N) (f : F)
    (hpure : ∀ x ∈ a.val, ⦃ True ⦄ inst.call_mut f x ⦃ fun r => r.2 = f; E ⦄)
    (hok : ∀ b : Array U N, (∀ i, (hi : i < N.val) →
      ⦃ True ⦄ inst.call_mut f (a.val[i]'(by have := a.property; omega))
        ⦃ fun y => y.1 = b.val[i]'(by have := b.property; omega) ⦄) → Q b) :
    ⦃ True ⦄
    rust_primitives.slice.array_map inst a f
    ⦃ Q; E ⦄ := by
  have ha := a.property
  have hfold := foldlM_map_spec inst f a.val [] f rfl
    (Q := fun res => res.2 = f ∧ res.1.length = a.val.length ∧
      ∀ i, (hi : i < a.val.length) →
        ∃ y, inst.call_mut f a.val[i] = ok y ∧ res.1[i]? = some y.1) (E := E)
    hpure (fun res h1 h2 _ h4 => ⟨h1, by simpa using h2, by simpa using h4⟩)
  -- The fold returns the pointwise images, or fails or diverges as `E` allows.
  obtain ⟨hres, hfail, hdiv⟩ := triple_cases hfold
  vcgen [rust_primitives.slice.array_map]
  · exact hfail _ _ ‹_›
  · exact hdiv ‹_›
  · rename_i res _ h
    obtain ⟨-, hlen, hpt⟩ := hres _ h
    refine hok _ fun i hi => ?_
    obtain ⟨y, hy, hidx⟩ := hpt i (by omega)
    rw [Aeneas.Std.triple_iff_exists_ok]
    refine ⟨y, hy, ?_⟩
    dsimp only at hlen hidx
    have hlt : i < res.length := by omega
    rw [List.getElem?_eq_getElem hlt] at hidx
    simpa [Array.from_val] using (Option.some.inj hidx).symm

end CoreModels
