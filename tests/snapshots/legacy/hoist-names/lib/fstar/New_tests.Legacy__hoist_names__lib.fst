module New_tests.Legacy__hoist_names__lib
#set-options "--fuel 0 --ifuel 1 --z3rlimit 15"
open FStar.Mul
open Core_models

let bump (v: u8) : (u8 & u8) =
  let v:u8 = Core_models.Num.impl_u8__wrapping_add v (mk_u8 1) in
  let hax_temp_output:u8 = v in
  v, hax_temp_output <: (u8 & u8)

let add (a b: u8) : u8 = Core_models.Num.impl_u8__wrapping_add a b

let mutated_hoist (b: bool) (y: u8) : u8 =
  let hoist1:u8 = mk_u8 0 in
  let hoist2:u8 = mk_u8 0 in
  let ((hoist1: u8), (hoist2: u8), (y: u8)), (r: u8) =
    if b
    then
      let hoist1:u8 = mk_u8 1 in
      let hoist2:u8 = mk_u8 1 in
      let (tmp0: u8), (out: u8) = bump y in
      let y:u8 = tmp0 in
      let hoist4:u8 = out in
      let (tmp0: u8), (out: u8) = bump y in
      let y:u8 = tmp0 in
      (hoist1, hoist2, y <: (u8 & u8 & u8)), add hoist4 out <: ((u8 & u8 & u8) & u8)
    else (hoist1, hoist2, y <: (u8 & u8 & u8)), mk_u8 0 <: ((u8 & u8 & u8) & u8)
  in
  add (add hoist1 hoist2 <: u8) r
