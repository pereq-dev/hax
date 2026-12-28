module
public import Hax

@[expose] public section

/-! # Tests for `Hax.Tactic.HaxVcgen` -/

set_option experimental.vcgen true

open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM
open _root_.Std.WP

namespace Hax.Tests

/-! ## Preconditions -/

/-- A precondition that panics on some inputs. -/
private def smallPre (x : U32) : RustM Prop := do
  if x.val > 100 then fail .panic else ok (x.val < 10)

-- The failing branch contradicts the precondition, so it leaves no goal.
example (x : U32) (h : (smallPre x).holds) : ⦃ True ⦄ ok x ⦃ fun r => r.val < 10 ⦄ := by
  hax_vcgen [smallPre]

/-- A precondition with checked arithmetic. -/
private def sumPre (x y : U32) : RustM Prop := do
  let s ← x + y
  ok (s.val < 100)

-- An overflow in the precondition contradicts it, and leaves no `mayFail` goal.
example (x y : U32) (h : (sumPre x y).holds) : ⦃ True ⦄ x + y ⦃ fun r => r.val < 100 ⦄ := by
  hax_vcgen [sumPre]
  all_goals grind

-- A goal without a program.
example (x : U32) (h : (smallPre x).holds) : x.val < 10 := by
  hax_vcgen [smallPre]

-- Several contracts, one of which contains another one.
example (x y : U32) (hx : (smallPre x).holds) (hy : (do let _ ← x + y; ok (smallPre y).holds).holds) :
    x.val + y.val < 20 := by
  hax_vcgen [smallPre]
  omega

-- A contract that never holds closes the goal.
example (h : (do let _ ← (fail .panic : RustM U32); ok True).holds) : 1 = 2 := by
  hax_vcgen

-- A contract on which another hypothesis depends is not run twice.
example (x : U32) (P : (smallPre x).holds → Prop) (h : (smallPre x).holds) (_ : P h) :
    x.val < 10 := by
  hax_vcgen [smallPre]

-- A contract under a binder is left to the proof.
example (h : ∀ x, (smallPre x).holds) : (1#u32 : U32).val < 10 := by
  have := h 1#u32
  hax_vcgen [smallPre]

/-! ## Postconditions and callees with contracts -/

private def double (x : U32) : RustM U32 := x + x

private def doublePost (x r : U32) : RustM Prop := do
  let s ← x + x
  ok (r = s)

-- A postcondition that is a program.
private theorem double_spec (x : U32) (h : (smallPre x).holds) :
    ⦃ True ⦄ double x ⦃ fun r => (doublePost x r).holds ⦄ := by
  hax_vcgen [smallPre, double, doublePost]
  all_goals grind

-- A callee whose specification has contracts.
example (x : U32) (h : x.val < 5) : ⦃ True ⦄ double x ⦃ fun r => r.val < 10 ⦄ := by
  hax_vcgen [double_spec, smallPre, doublePost]
  all_goals grind

-- One call of plain `vcgen` runs both the program and its postcondition.
example (x : U32) (h : x.val < 10) : ⦃ True ⦄ double x ⦃ fun r => (doublePost x r).holds ⦄ := by
  vcgen [double, doublePost] <;> grind

/-! ## Exception postconditions -/

-- `⊥` and `⊤` as typed, which are those of Mathlib, and `⊥` by default.
example (x y : U32) (h : x.val + y.val < 10) : ⦃ True ⦄ x + y ⦃ fun r => r.val < 10 ⦄ := by
  hax_vcgen
  all_goals grind

example (x y : U32) (h : x.val + y.val < 10) : ⦃ True ⦄ x + y ⦃ fun r => r.val < 10; ⊥ ⦄ := by
  hax_vcgen
  · omega
  · -- The overflow is excluded.
    guard_target =ₛ False
    scalar_tac

example (x y : U32) : ⦃ True ⦄ x + y ⦃ fun r => r.val = x.val + y.val; ⊤ ⦄ := by
  hax_vcgen

-- A callee whose specification excludes exceptions, in a proof that allows them.
private opaque total : U32 → RustM U32

example (htotal : ∀ x, ⦃ True ⦄ total x ⦃ fun r => r = x ⦄) (x : U32) :
    ⦃ True ⦄ total x ⦃ fun r => r = x; ⊤ ⦄ := by
  hax_vcgen

/-! ## Triples as hypotheses -/

-- They stay, as `vcgen` uses them as specifications.
example (x : U32) (h : ⦃ True ⦄ total x ⦃ fun r => r = x ⦄) :
    ⦃ True ⦄ total x ⦃ fun r => r = x ⦄ := by
  hax_vcgen

-- What a triple says about a known program.
example (x : U32) (h : ⦃ True ⦄ (do let y ← x + 1#u32; ok y) ⦃ fun r => r.val = 1 ⦄) :
    x.val = 0 := by
  hax_vcgen at h
  grind

/-! ## `hax_vcgen at` -/

-- A contract, and only the given one.
example (x y : U32) (hx : (smallPre x).holds) (hy : (smallPre y).holds) :
    x.val < 10 ∧ (smallPre y).holds := by
  hax_vcgen [smallPre] at hx
  exact ⟨‹_›, hy⟩

private def alwaysFails (_ : U32) : RustM U32 := fail .panic

-- A program that never succeeds contradicts the triple.
example (h : ⦃ True ⦄ alwaysFails 1#u32 ⦃ fun r => r.val = 0 ⦄) : 1 = 2 := by
  hax_vcgen [alwaysFails] at h

-- Below binders, the hypothesis is replaced by one with a premise for each path.
/--
trace: case vc1
h : ∀ (x : U32) (p : Prop), p
⊢ 1 = 2
-/
#guard_msgs in
example (h : ∀ x, ⦃ True ⦄ alwaysFails x ⦃ fun r => r.val = 0 ⦄) : 1 = 2 := by
  hax_vcgen [alwaysFails] at h
  trace_state
  exact h 0#u32 _

example (y : U32) (h : ∀ x : U32, x.val < 5 → ⦃ True ⦄ (do let z ← x + y; ok z) ⦃ fun r => r.val = 1 ⦄) :
    y.val = 1 := by
  hax_vcgen at h
  apply h 0#u32 (by simp)
  grind

example (h : ∀ x, (smallPre x).holds) (y : U32) : y.val < 10 := by
  hax_vcgen [smallPre] at h
  apply h y; grind

-- A nested binder, on whose variable the postcondition depends.
example (h : ∀ x y : U32, (sumPre x y).holds) (a b : U32) : a.val + b.val < 200 := by
  hax_vcgen [sumPre] at h
  apply h a b; grind

/--
error: Tactic `hax_vcgen` failed: expected `x.holds` or `⦃ True ⦄ x ⦃ Q ⦄`, got
  x = 1#u32

x : U32
h : x = 1#u32
⊢ True
-/
#guard_msgs in
example (x : U32) (h : x = 1#u32) : True := by
  hax_vcgen at h

/-! ## Missing specifications -/

private opaque unspecced : U32 → RustM U32

/--
error: No spec found for program unspecced (UScalar.ofNatCore 1 ⋯).

The function called here needs a specification: tag a lemma `⦃ P ⦄ f x ⦃ Q ⦄` about it with `@[spec]`, or unfold it with `hax_vcgen [f]`.
-/
#guard_msgs in
example : ⦃ True ⦄ (do let x ← unspecced 1#u32; ok x) ⦃ fun r => r.val = 1 ⦄ := by
  hax_vcgen

/-! ## Trait methods -/

private structure Next (Self : Type) where
  next : Self → RustM Self

@[reducible] private def nextU32 : Next U32 := { next := fun x => x + 1#u32 }

/--
error: No spec found for program { next := fun x => x + UScalar.ofNatCore 1 ⋯ }.next x.

This is a call of the trait method `Next.next` on a concrete type. Unfold it with `hax_vcgen [Next.next]`, or in the whole file with `attribute [local spec] Next.next`.
-/
#guard_msgs in
example (x : U32) : ⦃ True ⦄ nextU32.next x ⦃ fun r => r.val = x.val + 1 ⦄ := by
  hax_vcgen

example (x : U32) (h : x.val < 5) : ⦃ True ⦄ nextU32.next x ⦃ fun r => r.val = x.val + 1 ⦄ := by
  hax_vcgen [Next.next] <;> grind

-- The methods of an abstract instance cannot be unfolded.
/--
error: No spec found for program inst.next x.

The function called here needs a specification: tag a lemma `⦃ P ⦄ f x ⦃ Q ⦄` about it with `@[spec]`, or unfold it with `hax_vcgen [f]`.
-/
#guard_msgs in
example (inst : Next U32) (x : U32) : ⦃ True ⦄ inst.next x ⦃ fun r => r.val = 1 ⦄ := by
  hax_vcgen

example (inst : Next U32) (x : U32) (h : ∀ y, ⦃ True ⦄ inst.next y ⦃ fun r => r.val = 1 ⦄) :
    ⦃ True ⦄ inst.next x ⦃ fun r => r.val = 1 ⦄ := by
  hax_vcgen

private structure NextTwice (Self : Type) where
  NextInst : Next Self
  nextTwice : Self → RustM Self

-- The same holds for the methods of a supertrait of an abstract instance.
/--
error: No spec found for program inst.NextInst.next x.

The function called here needs a specification: tag a lemma `⦃ P ⦄ f x ⦃ Q ⦄` about it with `@[spec]`, or unfold it with `hax_vcgen [f]`.
-/
#guard_msgs in
example (inst : NextTwice U32) (x : U32) : ⦃ True ⦄ inst.NextInst.next x ⦃ fun r => r.val = 1 ⦄ := by
  hax_vcgen

-- `==` is unfolded without being named.
example (x y : U32) :
    ⦃ True ⦄ core.cmp.PartialEq.eq core.U32.Insts.CoreCmpPartialEqU32 x y ⦃ fun r => r = true ↔ x = y ⦄ := by
  hax_vcgen
  grind

end Hax.Tests
