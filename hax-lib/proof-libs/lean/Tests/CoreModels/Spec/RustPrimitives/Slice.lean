module
public import CoreModels

@[expose] public section

/-! # Tests for the `rust_primitives::slice` specs

Each spec is used once with a partial-correctness postcondition `⇓?`, which accepts every
failure and divergence, on unconstrained inputs, and once with a total-correctness postcondition
`⇓`, with the facts that rule out a panic in context.

The closures and `PartialEq` instances are abstract. A partial-correctness triple about them allows them to fail
or diverge; a total-correctness one does not. -/

open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM
open Std.Do

set_option linter.deprecated.syntax false

namespace CoreModels.Tests

/-! ## `array_map` -/

example {T U F : Type} {N : Usize} (inst : core.ops.function.FnMut F T U) (a : Std.Array T N)
    (f : F) (hf : ∀ x, ⦃ ⌜ True ⌝ ⦄ inst.call_mut f x ⦃ ⇓? r => ⌜ r.2 = f ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ rust_primitives.slice.array_map inst a f
    ⦃ ⇓? b => ⌜ ∀ i, (hi : i < N.val) →
      ⦃ ⌜ True ⌝ ⦄ inst.call_mut f (a.val[i]'(by have := a.property; omega))
        ⦃ ⇓ y => ⌜ y.1 = b.val[i]'(by have := b.property; omega) ⌝ ⦄ ⌝ ⦄ := by
  mvcgen
  exact hf _ trivial

example {T U F : Type} {N : Usize} (inst : core.ops.function.FnMut F T U) (a : Std.Array T N)
    (f : F) (hf : ∀ x, ⦃ ⌜ True ⌝ ⦄ inst.call_mut f x ⦃ ⇓ r => ⌜ r.2 = f ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ rust_primitives.slice.array_map inst a f
    ⦃ ⇓ b => ⌜ ∀ i, (hi : i < N.val) →
      ⦃ ⌜ True ⌝ ⦄ inst.call_mut f (a.val[i]'(by have := a.property; omega))
        ⦃ ⇓ y => ⌜ y.1 = b.val[i]'(by have := b.property; omega) ⌝ ⦄ ⌝ ⦄ := by
  mvcgen
  exact hf _ trivial

example {T U F : Type} (inst : core.ops.function.Fn F T U) (f : F) (l : List T)
    (hf : ∀ x, ⦃ ⌜ True ⌝ ⦄ inst.call f x ⦃ ⇓? _ => ⌜ True ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ rust_primitives.slice.array_map_go inst f l
    ⦃ ⇓? rl => ⌜ rl.length = l.length ⌝ ⦄ := by
  mvcgen
  · exact hf _ trivial
  · rename_i h; exact h.1

example {T U F : Type} (inst : core.ops.function.Fn F T U) (f : F) (l : List T)
    (hf : ∀ x, ⦃ ⌜ True ⌝ ⦄ inst.call f x ⦃ ⇓ _ => ⌜ True ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ rust_primitives.slice.array_map_go inst f l
    ⦃ ⇓ rl => ⌜ rl.length = l.length ⌝ ⦄ := by
  mvcgen
  · exact hf _ trivial
  · rename_i h; exact h.1

/-- A partial-correctness goal with a total closure: `mvcgen` weakens the closure's triple and
leaves the identity implication between the two success postconditions. -/
example {T U F : Type} {N : Usize} (inst : core.ops.function.FnMut F T U) (a : Std.Array T N)
    (f : F) (hf : ∀ x, ⦃ ⌜ True ⌝ ⦄ inst.call_mut f x ⦃ ⇓ r => ⌜ r.2 = f ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ rust_primitives.slice.array_map inst a f
    ⦃ ⇓? b => ⌜ ∀ i, (hi : i < N.val) →
      ⦃ ⌜ True ⌝ ⦄ inst.call_mut f (a.val[i]'(by have := a.property; omega))
        ⦃ ⇓ y => ⌜ y.1 = b.val[i]'(by have := b.property; omega) ⌝ ⦄ ⌝ ⦄ := by
  have h := hf
  mvcgen [h]
  exact id

/-! ## `array_from_fn` -/

example {T F : Type} (N : Usize) (inst : core.ops.function.FnMut F Usize T) (c : F)
    (hc : ∀ i, ⦃ ⌜ True ⌝ ⦄ inst.call_mut c i ⦃ ⇓? r => ⌜ r.2 = c ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ rust_primitives.slice.array_from_fn N inst c
    ⦃ ⇓? a => ⌜ ∀ i : Nat, (hi : i < N.val) →
      ⦃ ⌜ True ⌝ ⦄ inst.call_mut c ⟨BitVec.ofNat _ i⟩
        ⦃ ⇓ r => ⌜ r.1 = a.val[i]'(by have := a.property; omega) ⌝ ⦄ ⌝ ⦄ := by
  mvcgen
  exact hc _ trivial

example {T F : Type} (N : Usize) (inst : core.ops.function.FnMut F Usize T) (c : F)
    (hc : ∀ i, ⦃ ⌜ True ⌝ ⦄ inst.call_mut c i ⦃ ⇓ r => ⌜ r.2 = c ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ rust_primitives.slice.array_from_fn N inst c
    ⦃ ⇓ a => ⌜ ∀ i : Nat, (hi : i < N.val) →
      ⦃ ⌜ True ⌝ ⦄ inst.call_mut c ⟨BitVec.ofNat _ i⟩
        ⦃ ⇓ r => ⌜ r.1 = a.val[i]'(by have := a.property; omega) ⌝ ⦄ ⌝ ⦄ := by
  mvcgen
  exact hc _ trivial

-- A closure that counts its calls and produces its index; partially correct in the first example,
-- total in the second.
example (N : Usize) (inst : core.ops.function.FnMut Nat Usize Nat)
    (hc : ∀ k c, ⦃ ⌜ True ⌝ ⦄ inst.call_mut c k ⦃ ⇓? r => ⌜ r.1 = c ∧ r.2 = c + 1 ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ rust_primitives.slice.array_from_fn N inst 0
    ⦃ ⇓? a => ⌜ ∀ i : Nat, (hi : i < N.val) → a.val[i]'(by have := a.property; omega) = i ⌝ ⦄ := by
  -- `mvcgen` cannot guess the invariant, so the spec is instantiated first.
  have h := fun {Q} => @rust_primitives.slice.array_from_fn_inv_spec Nat Nat N Q inst
    (fun k c => c = k) (fun k y => y = k) 0 rfl
  mvcgen [-rust_primitives.slice.array_from_fn_spec, h]
  subst_vars
  exact hc _ _ trivial

example (N : Usize) (inst : core.ops.function.FnMut Nat Usize Nat)
    (hc : ∀ k c, ⦃ ⌜ True ⌝ ⦄ inst.call_mut c k ⦃ ⇓ r => ⌜ r.1 = c ∧ r.2 = c + 1 ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ rust_primitives.slice.array_from_fn N inst 0
    ⦃ ⇓ a => ⌜ ∀ i : Nat, (hi : i < N.val) → a.val[i]'(by have := a.property; omega) = i ⌝ ⦄ := by
  -- `mvcgen` cannot guess the invariant, so the spec is instantiated first.
  have h := fun {Q} => @rust_primitives.slice.array_from_fn_inv_spec Nat Nat N Q inst
    (fun k c => c = k) (fun k y => y = k) 0 rfl
  mvcgen [-rust_primitives.slice.array_from_fn_spec, h]
  subst_vars
  exact hc _ _ trivial

/-! ## `slice_contains` -/

example {T : Type} (inst : core.cmp.PartialEq T T) (s : Slice T) (x : T)
    (heq : ∀ y, ⦃ ⌜ True ⌝ ⦄ inst.eq y x ⦃ ⇓? _ => ⌜ True ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ rust_primitives.slice.slice_contains inst s x
    ⦃ ⇓? r => ⌜ r = false → ∀ y ∈ s.val, ⦃ ⌜ True ⌝ ⦄ inst.eq y x ⦃ ⇓ b => ⌜ b = false ⌝ ⦄ ⌝ ⦄ := by
  mvcgen
  exact heq _ trivial

example {T : Type} (inst : core.cmp.PartialEq T T) (s : Slice T) (x : T)
    (heq : ∀ y, ⦃ ⌜ True ⌝ ⦄ inst.eq y x ⦃ ⇓ _ => ⌜ True ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ rust_primitives.slice.slice_contains inst s x
    ⦃ ⇓ r => ⌜ r = false → ∀ y ∈ s.val, ⦃ ⌜ True ⌝ ⦄ inst.eq y x ⦃ ⇓ b => ⌜ b = false ⌝ ⦄ ⌝ ⦄ := by
  mvcgen
  exact heq _ trivial

end CoreModels.Tests
