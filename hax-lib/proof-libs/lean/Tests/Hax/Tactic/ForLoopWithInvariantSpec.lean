module
public import Hax

@[expose] public section

/-! # Tests for `Hax.Tactic.ForLoopWithInvariantSpec` -/

open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM ControlFlow Error ScalarElab
open Std.Do
open Std.Tactic

namespace Hax.Tests

/-! ## End-to-end signed test (backwards-compatible `forLoopWithInvariant_spec` alias)

A concrete `for i in (0 : i32) .. 5` loop with invariant `acc.val = 0`, proven through
the signed `forLoopWithInvariant_spec`; no extraction involved. -/

example :
    ⦃ ⌜ True ⌝ ⦄
    Hax.forLoopWithInvariant core.I32.Insts.CoreIterRangeStep
      (fun (_ : I32) (acc : I32) => (ok (acc.val = 0) : RustM Prop))
      (fun (_ : I32) (acc : I32) => (ok acc : RustM I32))
      { start := (0#i32), «end» := (5#i32) } (0#i32)
    ⦃ ⇓ r => ⌜ (ok (r.val = 0) : RustM Prop).holds ⌝ ⦄ := by
  refine forLoopWithInvariant_spec
    (fun _ acc => ok acc) (0#i32) (0#i32) (5#i32)
    (fun _ acc => ok (acc.val = 0)) (by scalar_tac) ?_ ?_
  · -- h_init : `(inv 0 0).holds`, i.e. `(0 : I32).val = 0`
    simp [RustM.holds, Triple, WP.wp, PredTrans.apply]
  · -- h_step : the identity body preserves `acc.val = 0`
    intro acc i _ _ hinv
    have hacc : acc.val = 0 := by
      simpa [RustM.holds, Triple, WP.wp, PredTrans.apply] using hinv
    simp [Triple, WP.wp, PredTrans.apply, RustM.holds, hacc]

/-! ## Issue #2423 regression test (`u32` loop through `for_loop_with_invariant` and `hax_mvcgen`)

Models the extracted Rust function:
```rust
#[hax_lib::ensures(|res| res == n)]
fn loop_proof(n: u32) -> u32 {
    let mut result = 0;
    for i in 0..n {
        result += 1;
    }
    result
}
```
Exercises both the `for_loop_with_invariant` tactic rewrite and automatic `@[spec]`
resolution via `hax_mvcgen` for `U32`. -/

example (n : U32) :
    ⦃ ⌜ True ⌝ ⦄
    loop (fun (x : core.ops.range.Range U32 × U32) => do
      let (o, iter') ←
        core.ops.range.Range.Insts.CoreIterTraitsIteratorIterator.next
          core.U32.Insts.CoreIterRangeStep x.1
      match o with
      | core.option.Option.None => ok (done x.2)
      | core.option.Option.Some _ =>
        let res' ← x.2 + 1#u32
        ok (cont (iter', res')))
      ({ start := 0#u32, «end» := n }, 0#u32)
    ⦃ ⇓ r => ⌜ r = n ⌝ ⦄ := by
  for_loop_with_invariant (fun (i : U32) (res : U32) => pure (res = i))
  hax_mvcgen
  all_goals grind

/-! ## All unsigned scalar types (`U8`, `U16`, `U32`, `U64`, `U128`, `Usize`) -/

uscalar
theorem «%S».forLoopWithInvariant_unsigned_count (n : «%S») :
    ⦃ ⌜ True ⌝ ⦄
    Hax.forLoopWithInvariant core.«%S».Insts.CoreIterRangeStep
      (fun (i : «%S») (res : «%S») => pure (res = i))
      (fun (_ : «%S») (res : «%S») => res + (UScalar.ofNatCore 1 (by scalar_tac) : «%S»))
      { start := (UScalar.ofNatCore 0 (by scalar_tac) : «%S»), «end» := n }
      (UScalar.ofNatCore 0 (by scalar_tac) : «%S»)
    ⦃ ⇓ r => ⌜ r = n ⌝ ⦄ := by
  hax_mvcgen
  all_goals grind

/-! ## All signed scalar types (`I8`, `I16`, `I32`, `I64`, `I128`, `Isize`) -/

iscalar
theorem «%S».forLoopWithInvariant_signed_count (s e : «%S») (h_le : s.val ≤ e.val) :
    ⦃ ⌜ True ⌝ ⦄
    Hax.forLoopWithInvariant core.«%S».Insts.CoreIterRangeStep
      (fun (i : «%S») (res : «%S») => pure (res = i))
      (fun (_ : «%S») (res : «%S») => res + (IScalar.ofIntCore 1 (by scalar_tac) : «%S»))
      { start := s, «end» := e } s
    ⦃ ⇓ r => ⌜ r = e ⌝ ⦄ := by
  hax_mvcgen
  all_goals grind

end Hax.Tests
