import LeanTutorial.Extraction
import Hax
open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM ControlFlow Error
open _root_.Std.WP

namespace lean_tutorial

theorem square.spec.proof (x : Std.U8) : square.spec x := by
  unfold square.spec square
  hax_vcgen <;> grind [Nat.le_mul_self]

end lean_tutorial
