module New_tests.Legacy__fstar_local_identifiers__lib
#set-options "--fuel 0 --ifuel 1 --z3rlimit 15"
open FStar.Mul
open Core_models

val distinct_binders (hax'6cc2b7 l_: u8) : Prims.Pure (u8 & u8) Prims.l_True (fun _ -> Prims.l_True)

val nested_binding (hax'6cc2b7 value: u8)
    : Prims.Pure (u8 & u8) Prims.l_True (fun _ -> Prims.l_True)

val unicode_identifiers (v_é hax'61cd85 v_中: u8)
    : Prims.Pure (u8 & u8 & u8) Prims.l_True (fun _ -> Prims.l_True)
