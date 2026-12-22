
-- Legacy lean backend for Hax
-- The Hax prelude library can be found in hax/proof-libs/legacy-lean
import Hax
import Std.Tactic.Do
import Std.Do.Triple
import Std.Tactic.Do.Syntax
open Std.Do
open Std.Tactic

set_option mvcgen.warning false
set_option linter.unusedVariables false


namespace new_tests.legacy__hoist_names__lib

@[spec]
def bump (v : u8) : RustM (rust_primitives.hax.Tuple2 u8 u8) := do
  let v : u8 ← (core_models.num.Impl_6.wrapping_add v (1 : u8));
  let hax_temp_output : u8 := v;
  (pure (rust_primitives.hax.Tuple2.mk v hax_temp_output))

@[spec]
def add (a : u8) (b : u8) : RustM u8 := do
  (core_models.num.Impl_6.wrapping_add a b)

@[spec]
def mutated_hoist (b : Bool) (y : u8) : RustM u8 := do
  let hoist1 : u8 := (0 : u8);
  let hoist2 : u8 := (0 : u8);
  let ⟨⟨hoist1, hoist2, y⟩, r⟩ ←
    if b then do
      let hoist1 : u8 := (1 : u8);
      let hoist2 : u8 := (1 : u8);
      let ⟨tmp0, out⟩ ← (bump y);
      let y : u8 := tmp0;
      let hoist4 : u8 := out;
      let ⟨tmp0, out⟩ ← (bump y);
      let y : u8 := tmp0;
      (pure (rust_primitives.hax.Tuple2.mk
        (rust_primitives.hax.Tuple3.mk hoist1 hoist2 y)
        (← (add hoist4 out))))
    else do
      (pure (rust_primitives.hax.Tuple2.mk
        (rust_primitives.hax.Tuple3.mk hoist1 hoist2 y)
        (0 : u8)));
  (add (← (add hoist1 hoist2)) r)

end new_tests.legacy__hoist_names__lib

