import Barrett.Extraction
import Hax
open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM ControlFlow Error
open _root_.Std.WP

namespace barrett

attribute [local spec] barrett_reduce

attribute [local grind =]
  Int32.toInt_toInt64 Int64.ofBitVec_int32ToBitVec
  Int64.toInt_inj Int32.toInt_inj
  Int64.le_iff_toInt_le Int32.lt_iff_toInt_lt
  Int.shiftRight_eq_div_pow

local grind_pattern Int32.toInt64_ofNat => (@OfNat.ofNat Int32 n _).toInt64

open Std

/-- Correctness of the signed Barrett reduction -/
theorem barrett_reduce.spec.proof (value : Std.I32) : barrett_reduce.spec value := by
  unfold spec
  hax_vcgen
  -- The results are congruent, and within the bounds.
  case vc1 | vc6 | vc7 =>
    simp [BARRETT_MULTIPLIER, BARRETT_R, BARRETT_SHIFT, FIELD_MODULUS] at *
    grind
  -- Nothing overflows, in the function or in its specification.
  case vc2 | vc3 | vc4 | vc5 | vc13 | vc14 | vc17 | vc18 =>
    simp [BARRETT_MULTIPLIER, BARRETT_R, BARRETT_SHIFT, FIELD_MODULUS] at *
  case vc8 | vc9 | vc10 | vc11 | vc12 | vc15 | vc16 | vc19 | vc20 =>
    simp [BARRETT_MULTIPLIER, BARRETT_R, BARRETT_SHIFT, FIELD_MODULUS] at *
    grind

end barrett
