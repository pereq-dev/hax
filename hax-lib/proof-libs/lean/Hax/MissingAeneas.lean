module
public import Aeneas
public import CoreModels.Core
public import CoreModels.MissingAeneas

@[expose] public section

/-!

# Missing Aeneas

Material that should eventually be upstreamed into Aeneas.

-/

namespace Aeneas.Std
open _root_.Std.WP

/-- The program `x` returns a true proposition. Contracts are programs that return a `Prop`, so
this is how a precondition or a postcondition is stated. `vcgen` steps through a postcondition of this
form, but would stop at `True ⊑ wp …` or a triple. -/
abbrev RustM.holds (x : RustM Prop) : Prop := wp x (fun p => p) Lean.Order.bot

open Lean.Order in
/-- Run the program of a hypothesis `x.holds` in front of the goal `Q`: `vcgen` steps through `x`
and leaves `Q` with what it learned about `x` as hypotheses. Paths on which `x` fails or diverges
contradict `h`, so they are allowed (`Lean.Order.top`). -/
theorem RustM.holds_elim {x : RustM Prop} {Q : Prop} (h : x.holds)
    (k : True ⊑ wp x (fun p => p → Q) Lean.Order.top) : Q := by
  have k := k trivial
  cases x using RustM.wp_cases <;> simp_all

theorem RustM.deterministic (f : RustM α) [Inhabited α] :
    ∃ a, ⦃ True ⦄ f ⦃ fun r => r = a; Lean.Order.top ⦄ := by
  cases f using RustM.wp_cases <;> simp [RustM.triple_iff_wp]

noncomputable def RustM.toPure (f : RustM α) [Inhabited α] : α :=
  f.deterministic.choose

theorem RustM.toPure_spec_mayThrow (f : RustM α) [Inhabited α] :
    ⦃ True ⦄ f ⦃ fun r => r = f.toPure; Lean.Order.top ⦄ :=
  f.deterministic.choose_spec

theorem RustM.toPure_spec (f : RustM α) [Inhabited α] {P : Prop} {Q : α → Prop} {E : RustM.EPosts}
    (h : ⦃ P ⦄ f ⦃ Q; E ⦄) :
    ⦃ P ⦄ f ⦃ fun r => r = f.toPure; E ⦄ := by
  have hp := RustM.triple_iff_wp.1 f.toPure_spec_mayThrow
  refine ⟨fun hP => ?_⟩
  have h := h.le_wp hP
  generalize f.toPure = a at hp ⊢
  cases f using RustM.wp_cases <;> simp_all

attribute [spec] Function.uncurry lift

/- Aeneas translates the coercion of an array to a slice into a call to this model. -/
attribute [spec] CoreModels.core.array.Array.as_slice

/-- A total-correctness `spec` on `RustM` means the program returns: failure is the only
effect, and both failure and divergence falsify `spec`. -/
theorem WP.spec_imp_exists {α : Type u} {m : RustM α} {P : WP.Post α} :
    WP.spec m P → (∃ y, m = .ok y ∧ P y) := by
  cases m with
  | ret y => intro h; exact ⟨y, rfl, by simpa using h⟩
  | vis i k => intro h; exact ((WP.spec_vis i k).1 h).elim
  | div => intro h; exact (WP.spec_div.1 h).elim

end Aeneas.Std

open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM ControlFlow Error
open _root_.Std.WP

namespace Hax

/-! ## Loop-over-range specs

`loop`-over-`core.ops.range.Range` characterisations of a Rust `for i in s..e` loop,
signed (`IScalar ty`) and unsigned (`UScalar ty`). These belong in Aeneas proper; they
live here until they can be upstreamed. -/

/-- Loop-over-range spec, signed index type; induction on `(e.val - start.val).toNat`. -/
theorem loop_range_spec {ty : IScalarTy} {β : Type}
    (body : (core.ops.range.Range (IScalar ty) × β) →
      RustM (ControlFlow (core.ops.range.Range (IScalar ty) × β) β))
    (init : β) (s e : IScalar ty) (inv : IScalar ty → β → RustM Prop)
    (h_le : s.val ≤ e.val)
    (h_init : (inv s init).holds)
    (h_step : ∀ acc (i : IScalar ty), s.val ≤ i.val → i.val ≤ e.val →
      (inv i acc).holds →
      ⦃ True ⦄
      body ({ start := i, «end» := e }, acc)
      ⦃ fun r => match r with
        | .cont (iter', acc') =>
          i.val < e.val ∧ iter'.«end» = e ∧ iter'.start.val = i.val + 1
            ∧ (inv iter'.start acc').holds
        | .done y => (inv e y).holds ⦄) :
    ⦃ True ⦄
    loop body ({ start := s, «end» := e }, init)
    ⦃ fun r => (inv e r).holds ⦄ := by
  suffices gen : ∀ (n : Nat) (acc : β) (start : IScalar ty),
    (e.val - start.val).toNat = n →
    s.val ≤ start.val → start.val ≤ e.val →
    (inv start acc).holds →
    ⦃ True ⦄ loop body ({ start := start, «end» := e }, acc)
    ⦃ fun r => (inv e r).holds ⦄ by
    exact gen _ init s rfl (le_refl _) h_le h_init
  intro n
  induction n with
  | zero =>
    intro acc start hn hs_le hse_le hinv
    have hs := h_step acc start hs_le hse_le hinv
    obtain ⟨r, hbody, hpost⟩ := triple_iff_exists_ok.1 hs
    rw [loop.eq_def, hbody, bind_ok]
    match r with
    | .cont (iter', acc') =>
      simp at hpost; exact absurd hpost.1 (by omega)
    | .done y =>
      exact (triple_iff_post_of_eq_ok rfl).2 hpost
  | succ n ih =>
    intro acc start hn hs_le hse_le hinv
    have hs := h_step acc start hs_le hse_le hinv
    obtain ⟨r, hbody, hpost⟩ := triple_iff_exists_ok.1 hs
    rw [loop.eq_def, hbody, bind_ok]
    match r with
    | .done y =>
      exact (triple_iff_post_of_eq_ok rfl).2 hpost
    | .cont (iter', acc') =>
      simp at hpost
      obtain ⟨hlt, hend, hstart, hinv'⟩ := hpost
      have hiter : iter' = { start := iter'.start, «end» := e } := by
        cases iter'; cases hend; rfl
      rw [hiter]
      exact ih acc' iter'.start
        (by rw [hstart]; omega) (by rw [hstart]; omega) (by rw [hstart]; omega) hinv'

set_option maxHeartbeats 2000000 in
/-- Loop-over-range spec, unsigned index type; induction on `e.val - start.val`. -/
theorem loop_range_spec_unsigned {ty : UScalarTy} {β : Type}
    (body : (core.ops.range.Range (UScalar ty) × β) →
      RustM (ControlFlow (core.ops.range.Range (UScalar ty) × β) β))
    (init : β) (s e : UScalar ty) (inv : UScalar ty → β → RustM Prop)
    (h_le : s.val ≤ e.val)
    (h_init : (inv s init).holds)
    (h_step : ∀ acc (i : UScalar ty), s.val ≤ i.val → i.val ≤ e.val →
      (inv i acc).holds →
      ⦃ True ⦄
      body ({ start := i, «end» := e }, acc)
      ⦃ fun r => match r with
        | .cont (iter', acc') =>
          i.val < e.val ∧ iter'.«end» = e ∧ iter'.start.val = i.val + 1
            ∧ (inv iter'.start acc').holds
        | .done y => (inv e y).holds ⦄) :
    ⦃ True ⦄
    loop body ({ start := s, «end» := e }, init)
    ⦃ fun r => (inv e r).holds ⦄ := by
  suffices gen : ∀ (n : Nat) (acc : β) (start : UScalar ty),
    e.val - start.val = n →
    s.val ≤ start.val → start.val ≤ e.val →
    (inv start acc).holds →
    ⦃ True ⦄ loop body ({ start := start, «end» := e }, acc)
    ⦃ fun r => (inv e r).holds ⦄ by
    exact gen _ init s rfl (Nat.le_refl _) h_le h_init
  intro n
  induction n with
  | zero =>
    intro acc start hn hs_le hse_le hinv
    have hs := h_step acc start hs_le hse_le hinv
    obtain ⟨r, hbody, hpost⟩ := triple_iff_exists_ok.1 hs
    rw [loop.eq_def, hbody, bind_ok]
    match r with
    | .cont (iter', acc') =>
      simp at hpost; exact absurd hpost.1 (by omega)
    | .done y =>
      exact (triple_iff_post_of_eq_ok rfl).2 hpost
  | succ n ih =>
    intro acc start hn hs_le hse_le hinv
    have hs := h_step acc start hs_le hse_le hinv
    obtain ⟨r, hbody, hpost⟩ := triple_iff_exists_ok.1 hs
    rw [loop.eq_def, hbody, bind_ok]
    match r with
    | .done y =>
      exact (triple_iff_post_of_eq_ok rfl).2 hpost
    | .cont (iter', acc') =>
      simp at hpost
      obtain ⟨hlt, hend, hstart, hinv'⟩ := hpost
      have hiter : iter' = { start := iter'.start, «end» := e } := by
        cases iter'; cases hend; rfl
      rw [hiter]
      exact ih acc' iter'.start
        (by rw [hstart]; omega) (by rw [hstart]; omega) (by rw [hstart]; omega) hinv'

end Hax
