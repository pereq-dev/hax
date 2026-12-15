module New_tests.Legacy__fstar_local_identifiers__lib
#set-options "--fuel 0 --ifuel 1 --z3rlimit 15"
open FStar.Mul
open Core_models

let distinct_binders (hax'6cc2b7 l_: u8) : (u8 & u8) = hax'6cc2b7, l_ <: (u8 & u8)

let nested_binding (hax'6cc2b7 value: u8) : (u8 & u8) =
  let l_:u8 = value in
  hax'6cc2b7, l_ <: (u8 & u8)

let unicode_identifiers (v_é hax'61cd85 v_中: u8) : (u8 & u8 & u8) =
  v_é, hax'61cd85, v_中 <: (u8 & u8 & u8)
