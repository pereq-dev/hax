import Adc.Extraction
import Hax
open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM ControlFlow Error
open _root_.Std.WP

namespace adc

set_option maxHeartbeats 1000000

/-- Correctness of 32-bit addition with carry. -/
theorem adc_u32.spec.proof (a b carry_in : U32) : adc_u32.spec a b carry_in := by
  unfold adc_u32.spec adc_u32.pre adc_u32.post adc_u32
  hax_vcgen
  case vc2 =>
    -- The result and the carry add up to the sum.
    simp_all only [UScalar.cast_val_eq, UScalarTy.numBits, Nat.shiftRight_eq_div_pow,
      UScalar.le_equiv, Nat.reducePow, Int.natCast_emod, Nat.cast_add, Nat.cast_ofNat,
      UScalar.ofNatCore_val_eq, Int.natCast_ediv, Int.reduceToNat, Int.reducePow, beq_iff_eq]
    scalar_tac
  case vc3 =>
    -- The carry is at most 1.
    simp_all only [UScalar.cast_val_eq, UScalarTy.numBits, Nat.shiftRight_eq_div_pow,
      UScalar.le_equiv, Nat.reducePow, UScalar.ofNatCore_val_eq]
    scalar_tac
  -- Nothing overflows.
  case vc1 | vc4 | vc5 | vc6 => scalar_tac


end adc
