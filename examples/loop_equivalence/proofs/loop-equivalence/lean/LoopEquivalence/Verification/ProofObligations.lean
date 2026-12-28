import LoopEquivalence.Extraction
import Hax
open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM ControlFlow Error
open _root_.Std.WP

namespace loop_equivalence

/-! The proof does not depend on what `op` computes, only on the fact that it does not panic. The
value that `op u` returns is written `(op u).toPure`. -/

/-- `op` does not panic. -/
theorem op_total (u : Std.U64) : ⦃ True ⦄ op u ⦃ fun _ => True ⦄ := by
  hax_vcgen [op]
  grind

@[local spec]
theorem op_toPure (u : Std.U64) : ⦃ True ⦄ op u ⦃ fun r => r = (op u).toPure ⦄ :=
  RustM.toPure_spec _ (op_total u)

theorem g.spec.proof {N : Std.Usize} (arr : Array Std.U64 N) : g.spec arr := by
  unfold g.spec g.post g g_loop g_loop.body f f_loop f_loop.body
  -- The loop of `g`: after `i` iterations, `op` has been applied to the elements below `2 * i`.
  for_loop_with_invariant fun i r => pure (∀ k (hk : k < N.val),
    if k < 2 * i.val then r.val[k]'(by grind) = (op (arr.val[k]'(by grind))).toPure
    else r.val[k]'(by grind) = arr.val[k]'(by grind))
  -- The loop of `f`: after `i` iterations, `op` has been applied to the elements below `i`.
  for_loop_with_invariant fun i r => pure (∀ k (hk : k < N.val),
    if k < i.val then r.val[k]'(by grind) = (op (arr.val[k]'(by grind))).toPure
    else r.val[k]'(by grind) = arr.val[k]'(by grind))
  hax_vcgen
  -- The results of `g` and `f` are equal, for odd and for even `N`.
  case vc1 | vc10 => simp only [beq_iff_eq]; apply List.ext_getElem <;> grind
  -- There are no panics, and the invariants are preserved.
  all_goals grind

end loop_equivalence
