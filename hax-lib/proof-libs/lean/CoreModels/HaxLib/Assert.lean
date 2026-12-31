module
public import CoreModels.HaxLib.Prop

@[expose] public section

/-!
# Model of `hax_lib::assert`, `hax_lib::assert_prop` and `hax_lib::assume`

`assert` takes a `bool` and fails like Rust's `assert!`. `assert_prop` and `assume` take a
proposition, which has no effect at run time: they return `()`, and their specs provide the
proposition to the rest of the program. The spec of `assert_prop` requires a proof of it, the
spec of `assume` is an axiom.
-/

open Aeneas.Std
open Aeneas.Std.RustM
open Std.Do

namespace hax_lib

/-- Model of `hax_lib::assert`: fails if the formula is `false`. -/
@[spec] def assert (formula : Bool) : RustM Unit :=
  if formula then ok () else fail .panic

/-- The value of `assert_prop`. It is opaque: a proof can use only that it is `ok ()` when the
formula holds. It evaluates to `ok ()`, as in Rust. -/
opaque assertPropImpl (formula : Prop) : { x : RustM Unit // formula → x = ok () } :=
  ⟨ok (), fun _ => rfl⟩

/-- Model of `hax_lib::assert_prop`. See `assert_prop_spec` for the proof obligation. -/
def assert_prop (formula : Prop) : RustM Unit := (assertPropImpl formula).val

@[spec] theorem assert_prop_spec (formula : Prop) :
    ⦃ ⌜ formula ⌝ ⦄ assert_prop formula ⦃ ⇓ _ => ⌜ formula ⌝ ⦄ := by
  by_cases h : formula
  · simp [assert_prop, (assertPropImpl formula).property h, Triple, WP.wp, PredTrans.apply, h]
  · simp [Triple, h]

/-- Model of `hax_lib::assume`. See `assume_spec` for the assumption. -/
def assume (_formula : Prop) : RustM Unit := ok ()

/-- The assumed formula holds after `assume`, without a proof. This is an axiom, as in the F*
library: it is inconsistent for a false formula, and `#print axioms` lists it for every proof
that relies on an assumption. -/
@[spec] axiom assume_spec (formula : Prop) :
    ⦃ ⌜ True ⌝ ⦄ assume formula ⦃ ⇓ _ => ⌜ formula ⌝ ⦄

end hax_lib
