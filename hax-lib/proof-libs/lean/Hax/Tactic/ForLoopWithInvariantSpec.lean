module
public import Hax.Tactic.ForLoopWithInvariant

@[expose] public section

/-! # Spec lemmas for `forLoopWithInvariant`

The user-facing `forLoopWithInvariant_spec*` lemmas reduce to the `loop_range_spec*` lemmas in
`Hax.MissingAeneas`; `Iterator::next` on the range is handled by the
`core.«%S».Insts.CoreIterRangeStep.next_spec` lemmas in `CoreModels.Spec.Core.Iter`. -/

set_option autoImplicit false
set_option experimental.vcgen true

open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM ControlFlow Error ScalarElab
open _root_.Std.WP

/-! ## User-facing `@[spec]` lemmas (signed: `I8`, `I16`, `I32`, `I64`, `I128`, `Isize`) -/

iscalar @[spec]
theorem Hax.forLoopWithInvariant_spec_'S {β : Type}
    (body : «%S» → β → RustM β)
    (init : β) (s e : «%S») (inv : «%S» → β → RustM Prop)
    (h_le : s.val ≤ e.val)
    (h_init : (inv s init).holds)
    (h_step : ∀ acc (i : «%S»), s.val ≤ i.val → i.val < e.val →
      (inv i acc).holds →
      ⦃ True ⦄
      body i acc
      ⦃ fun r => ∀ (i' : «%S»), i'.val = i.val + 1 → (inv i' r).holds ⦄) :
    ⦃ True ⦄
    Hax.forLoopWithInvariant core.«%S».Insts.CoreIterRangeStep inv body
      { start := s, «end» := e } init
    ⦃ fun r => (inv e r).holds ⦄ := by
  unfold Hax.forLoopWithInvariant
  apply loop_range_spec _ init s e inv h_le h_init
  intro acc i hsi hie hinv
  -- `vcgen` would step into the program `inv` in `(inv _ _).holds`, so make `holds` opaque.
  generalize RustM.holds = holds at *
  vcgen [uncurry, h_step]
    <;> grind only [ScalarTac.IScalar.bounds, IScalar.eq_equiv]

/-! ## User-facing `@[spec]` lemmas (unsigned: `U8`, `U16`, `U32`, `U64`, `U128`, `Usize`) -/

uscalar @[spec]
theorem Hax.forLoopWithInvariant_spec_'S {β : Type}
    (body : «%S» → β → RustM β)
    (init : β) (s e : «%S») (inv : «%S» → β → RustM Prop)
    (h_le : s.val ≤ e.val)
    (h_init : (inv s init).holds)
    (h_step : ∀ acc (i : «%S»), s.val ≤ i.val → i.val < e.val →
      (inv i acc).holds →
      ⦃ True ⦄
      body i acc
      ⦃ fun r => ∀ (i' : «%S»), i'.val = i.val + 1 → (inv i' r).holds ⦄) :
    ⦃ True ⦄
    Hax.forLoopWithInvariant core.«%S».Insts.CoreIterRangeStep inv body
      { start := s, «end» := e } init
    ⦃ fun r => (inv e r).holds ⦄ := by
  unfold Hax.forLoopWithInvariant
  apply loop_range_spec_unsigned _ init s e inv h_le h_init
  intro acc i hsi hie hinv
  -- `vcgen` would step into the program `inv` in `(inv _ _).holds`, so make `holds` opaque.
  generalize RustM.holds = holds at *
  vcgen [uncurry, h_step]
    <;> grind only [ScalarTac.UScalar.bounds, UScalar.eq_equiv]
