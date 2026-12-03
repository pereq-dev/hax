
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


namespace new_tests.legacy__lean_native__lib

@[spec]
def spin (n : u8) : RustM Bool := do (spin n)
partial_fixpoint

set_option compiler.extract_closed false in
--  A closed right operand of `||` is not evaluated when the left one holds.
@[spec]
def closed_or (flag : Bool) : RustM Bool := do
  (rust_primitives.hax.logical_op.or_else flag (fun _ => do (spin (0 : u8))))

set_option compiler.extract_closed false in
--  A closed right operand of `&&` is not evaluated when the left one does not
--  hold.
@[spec]
def closed_and (flag : Bool) : RustM Bool := do
  (rust_primitives.hax.logical_op.and_then flag (fun _ => do (spin (0 : u8))))

end new_tests.legacy__lean_native__lib

