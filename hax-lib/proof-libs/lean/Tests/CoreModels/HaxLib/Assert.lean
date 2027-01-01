module
public import CoreModels

@[expose] public section

/-! # Tests for `hax_lib::assert`, `hax_lib::assert_prop` and `hax_lib::assume` -/

open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM
open Std.Do

set_option linter.deprecated.syntax false

namespace CoreModels.Tests

example : hax_lib.assert true = ok () := rfl

example : hax_lib.assert false = fail .panic := rfl

example : ⦃ ⌜ True ⌝ ⦄ hax_lib.assert true ⦃ ⇓ _ => ⌜ True ⌝ ⦄ := by
  mvcgen

example (p : Prop) (hp : p) :
    ⦃ ⌜ True ⌝ ⦄ hax_lib.assert_prop p ⦃ ⇓ _ => ⌜ p ⌝ ⦄ := by
  mvcgen

/-- A false proposition is not provable by unfolding `assert_prop`. -/
example : True := by
  fail_if_success
    have : hax_lib.assert_prop False = ok () := by
      first | rfl | simp [hax_lib.assert_prop]
  trivial

/-- The assumption implies the assertion after it. -/
theorem assume_then_assert (b : Bool) :
    ⦃ ⌜ True ⌝ ⦄
    (do
      let p ← hax_lib.prop.Prop.from_bool b
      hax_lib.assume p
      hax_lib.assert b)
    ⦃ ⇓ _ => ⌜ b = true ⌝ ⦄ := by
  mvcgen

/--
info: 'CoreModels.Tests.assume_then_assert' depends on axioms: [propext, Classical.choice, Quot.sound, hax_lib.assume_spec]
-/
#guard_msgs in
#print axioms assume_then_assert

end CoreModels.Tests
