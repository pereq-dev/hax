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

/-- The assumption implies the assertion after it. -/
example (b : Bool) (hb : b = true) :
    ⦃ ⌜ True ⌝ ⦄
    (do
      let p ← hax_lib.prop.Prop.from_bool b
      hax_lib.assume p
      hax_lib.assert b)
    ⦃ ⇓ _ => ⌜ b = true ⌝ ⦄ := by
  mvcgen

end CoreModels.Tests
