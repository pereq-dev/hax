module
public import CoreModels

@[expose] public section

/-! # Tests for the `rust_primitives::slice` specs

Each spec is used once with a partial-correctness postcondition `⊤`, which accepts every
failure and divergence, on unconstrained inputs, and once with a total-correctness postcondition,
with the facts that rule out a panic in context.

The closures and `PartialEq` instances are abstract. A partial-correctness triple about them allows them to fail
or diverge; a total-correctness one does not. -/

open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM
open _root_.Std.WP

set_option experimental.vcgen true

namespace CoreModels.Tests

/-! ## `array_map` -/

example {T U F : Type} {N : Usize} (inst : core.ops.function.FnMut F T U) (a : Std.Array T N)
    (f : F) (hf : ∀ x, ⦃ True ⦄ inst.call_mut f x ⦃ fun r => r.2 = f; ⊤ ⦄)
    (Q : Std.Array U N → Prop)
    (hQ : ∀ b : Std.Array U N, (∀ i, (hi : i < N.val) →
      ⦃ True ⦄ inst.call_mut f (a.val[i]'(by have := a.property; omega))
        ⦃ fun y => y.1 = b.val[i]'(by have := b.property; omega) ⦄) → Q b) :
    ⦃ True ⦄ rust_primitives.slice.array_map inst a f ⦃ Q; ⊤ ⦄ := by
  vcgen
  exact hQ _ ‹_›

example {T U F : Type} {N : Usize} (inst : core.ops.function.FnMut F T U) (a : Std.Array T N)
    (f : F) (hf : ∀ x, ⦃ True ⦄ inst.call_mut f x ⦃ fun r => r.2 = f ⦄)
    (Q : Std.Array U N → Prop)
    (hQ : ∀ b : Std.Array U N, (∀ i, (hi : i < N.val) →
      ⦃ True ⦄ inst.call_mut f (a.val[i]'(by have := a.property; omega))
        ⦃ fun y => y.1 = b.val[i]'(by have := b.property; omega) ⦄) → Q b) :
    ⦃ True ⦄ rust_primitives.slice.array_map inst a f ⦃ Q ⦄ := by
  vcgen
  exact hQ _ ‹_›

example {T U F : Type} (inst : core.ops.function.Fn F T U) (f : F) (l : List T)
    (hf : ∀ x, ⦃ True ⦄ inst.call f x ⦃ fun _ => True; ⊤ ⦄) :
    ⦃ True ⦄ rust_primitives.slice.array_map_go inst f l
    ⦃ fun rl => rl.length = l.length; ⊤ ⦄ := by
  vcgen
  rename_i h; exact h.1

example {T U F : Type} (inst : core.ops.function.Fn F T U) (f : F) (l : List T)
    (hf : ∀ x, ⦃ True ⦄ inst.call f x ⦃ fun _ => True ⦄) :
    ⦃ True ⦄ rust_primitives.slice.array_map_go inst f l
    ⦃ fun rl => rl.length = l.length ⦄ := by
  vcgen
  rename_i h; exact h.1

/-- A partial-correctness goal with a total closure: `vcgen` weakens the closure's triple. -/
example {T U F : Type} {N : Usize} (inst : core.ops.function.FnMut F T U) (a : Std.Array T N)
    (f : F) (hf : ∀ x, ⦃ True ⦄ inst.call_mut f x ⦃ fun r => r.2 = f ⦄)
    (Q : Std.Array U N → Prop)
    (hQ : ∀ b : Std.Array U N, (∀ i, (hi : i < N.val) →
      ⦃ True ⦄ inst.call_mut f (a.val[i]'(by have := a.property; omega))
        ⦃ fun y => y.1 = b.val[i]'(by have := b.property; omega) ⦄) → Q b) :
    ⦃ True ⦄ rust_primitives.slice.array_map inst a f ⦃ Q; ⊤ ⦄ := by
  vcgen
  exact hQ _ ‹_›

/-! ## `array_from_fn` -/

example {T F : Type} (N : Usize) (inst : core.ops.function.FnMut F Usize T) (c : F)
    (hc : ∀ i, ⦃ True ⦄ inst.call_mut c i ⦃ fun r => r.2 = c; ⊤ ⦄)
    (Q : Std.Array T N → Prop)
    (hQ : ∀ a : Std.Array T N, (∀ i : Nat, (hi : i < N.val) →
      ⦃ True ⦄ inst.call_mut c ⟨BitVec.ofNat _ i⟩
        ⦃ fun r => r.1 = a.val[i]'(by have := a.property; omega) ⦄) → Q a) :
    ⦃ True ⦄ rust_primitives.slice.array_from_fn N inst c ⦃ Q; ⊤ ⦄ := by
  vcgen
  exact hQ _ ‹_›

example {T F : Type} (N : Usize) (inst : core.ops.function.FnMut F Usize T) (c : F)
    (hc : ∀ i, ⦃ True ⦄ inst.call_mut c i ⦃ fun r => r.2 = c ⦄)
    (Q : Std.Array T N → Prop)
    (hQ : ∀ a : Std.Array T N, (∀ i : Nat, (hi : i < N.val) →
      ⦃ True ⦄ inst.call_mut c ⟨BitVec.ofNat _ i⟩
        ⦃ fun r => r.1 = a.val[i]'(by have := a.property; omega) ⦄) → Q a) :
    ⦃ True ⦄ rust_primitives.slice.array_from_fn N inst c ⦃ Q ⦄ := by
  vcgen
  exact hQ _ ‹_›

-- A closure that counts its calls and produces its index; partially correct in the first example,
-- total in the second.
example (N : Usize) (inst : core.ops.function.FnMut Nat Usize Nat)
    (hc : ∀ k c, ⦃ True ⦄ inst.call_mut c k ⦃ fun r => r.1 = c ∧ r.2 = c + 1; ⊤ ⦄) :
    ⦃ True ⦄ rust_primitives.slice.array_from_fn N inst 0
    ⦃ fun a => ∀ i : Nat, (hi : i < N.val) → a.val[i]'(by have := a.property; omega) = i; ⊤ ⦄ := by
  -- `vcgen` cannot guess the invariant, so the spec is instantiated first.
  have h := fun {Q E} => @rust_primitives.slice.array_from_fn_inv_spec Nat Nat N Q E inst
    (fun k c => c = k) (fun k y => y = k) 0 rfl
  vcgen [-rust_primitives.slice.array_from_fn_spec, h]
  all_goals grind

example (N : Usize) (inst : core.ops.function.FnMut Nat Usize Nat)
    (hc : ∀ k c, ⦃ True ⦄ inst.call_mut c k ⦃ fun r => r.1 = c ∧ r.2 = c + 1 ⦄) :
    ⦃ True ⦄ rust_primitives.slice.array_from_fn N inst 0
    ⦃ fun a => ∀ i : Nat, (hi : i < N.val) → a.val[i]'(by have := a.property; omega) = i ⦄ := by
  -- `vcgen` cannot guess the invariant, so the spec is instantiated first.
  have h := fun {Q E} => @rust_primitives.slice.array_from_fn_inv_spec Nat Nat N Q E inst
    (fun k c => c = k) (fun k y => y = k) 0 rfl
  vcgen [-rust_primitives.slice.array_from_fn_spec, h]
  all_goals grind

/-! ## `slice_contains` -/

example {T : Type} (inst : core.cmp.PartialEq T T) (s : Slice T) (x : T)
    (heq : ∀ y, ⦃ True ⦄ inst.eq y x ⦃ fun _ => True; ⊤ ⦄) (Q : Bool → Prop)
    (hQ : ∀ r, (r = false → ∀ y ∈ s.val, ⦃ True ⦄ inst.eq y x ⦃ fun b => b = false ⦄) → Q r) :
    ⦃ True ⦄ rust_primitives.slice.slice_contains inst s x ⦃ Q; ⊤ ⦄ := by
  vcgen
  exact hQ _ ‹_›

example {T : Type} (inst : core.cmp.PartialEq T T) (s : Slice T) (x : T)
    (heq : ∀ y, ⦃ True ⦄ inst.eq y x ⦃ fun _ => True ⦄) (Q : Bool → Prop)
    (hQ : ∀ r, (r = false → ∀ y ∈ s.val, ⦃ True ⦄ inst.eq y x ⦃ fun b => b = false ⦄) → Q r) :
    ⦃ True ⦄ rust_primitives.slice.slice_contains inst s x ⦃ Q ⦄ := by
  vcgen
  exact hQ _ ‹_›

end CoreModels.Tests
