module
public import CoreModels.HaxLib.Prop

@[expose] public section

/-!
# Model of `hax_lib::assert`, `hax_lib::assert_prop` and `hax_lib::assume`

`assert` takes a `bool` and fails like Rust's `assert!`. `assert_prop` and `assume` take a
proposition, which has no effect at run time: they return `()`, and their specs require the
proposition, so that `mvcgen` leaves it as a goal and provides it to the rest of the program.
-/

open Aeneas.Std
open Aeneas.Std.RustM
open Std.Do

namespace hax_lib

/-- Model of `hax_lib::assert`: fails if the formula is `false`. -/
@[spec] def assert (formula : Bool) : RustM Unit :=
  if formula then ok () else fail .panic

/-- Model of `hax_lib::assert_prop`. See `assert_prop_spec` for the proof obligation. -/
def assert_prop (_formula : Prop) : RustM Unit := ok ()

@[spec] theorem assert_prop_spec (formula : Prop) :
    ⦃ ⌜ formula ⌝ ⦄ assert_prop formula ⦃ ⇓ _ => ⌜ formula ⌝ ⦄ := by
  simp [assert_prop, Triple, WP.wp, PredTrans.apply]

/-- Model of `hax_lib::assume`. See `assume_spec` for the proof obligation. -/
def assume (_formula : Prop) : RustM Unit := ok ()

/-- The assumed formula is a precondition: a spec without it would be inconsistent for a
false formula. A proof admits the assumption where it discharges this goal. -/
@[spec] theorem assume_spec (formula : Prop) :
    ⦃ ⌜ formula ⌝ ⦄ assume formula ⦃ ⇓ _ => ⌜ formula ⌝ ⦄ := by
  simp [assume, Triple, WP.wp, PredTrans.apply]

end hax_lib
