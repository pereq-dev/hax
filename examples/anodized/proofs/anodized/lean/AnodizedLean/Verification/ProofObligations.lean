/- Discharges the obligations that `Extraction/ProofObligations.lean` states
with `sorry`: every `#[spec(..)]` in `src/lib.rs` holds, whether it was written
with `anodized` or with `hax_lib` directly. -/
import AnodizedLean.Extraction
import Hax
open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM ControlFlow Error
open Std.Do

set_option hax_mvcgen.warnings false

namespace anodized_example

theorem f1.spec.proof (x : Std.U8) : f1.spec x := by
  unfold spec; intro _; hax_mvcgen

theorem f2.spec.proof (x : Std.U8) : f2.spec x := by
  unfold spec; intro _; hax_mvcgen

theorem f3.spec.proof (x : Std.U8) : f3.spec x := by
  unfold spec post; hax_mvcgen [f3]

theorem f4.spec.proof (x : Std.U8) : f4.spec x := by
  unfold spec post; hax_mvcgen [f4]

theorem f5.spec.proof (x : Std.U8) : f5.spec x := by
  unfold spec post; hax_mvcgen [f5]

theorem mut_local.spec.proof (x : Std.U8) : mut_local.spec x := by
  unfold spec pre post; intro _
  hax_mvcgen [mut_local] <;> simp_all <;> scalar_tac

theorem mut_local_ref.spec.proof (x : Std.U8) : mut_local_ref.spec x := by
  unfold spec pre post; intro _
  hax_mvcgen [mut_local_ref] <;> simp_all <;> scalar_tac

theorem early_return.spec.proof (x : Std.U8) : early_return.spec x := by
  unfold spec post
  hax_mvcgen [early_return] <;> simp_all; scalar_tac

theorem early_return_ref.spec.proof (x : Std.U8) : early_return_ref.spec x := by
  unfold spec post
  hax_mvcgen [early_return_ref] <;> simp_all; scalar_tac

theorem sort_pair.spec.proof (x : Std.U8) (y : Std.U8) : sort_pair.spec x y := by
  unfold spec post
  hax_mvcgen [sort_pair] <;> simp_all; scalar_tac

theorem sort_pair_ref.spec.proof (x : Std.U8) (y : Std.U8) :
    sort_pair_ref.spec x y := by
  unfold spec post
  hax_mvcgen [sort_pair_ref] <;> simp_all; scalar_tac

theorem maintains_fn.spec.proof (x : Std.U8) : maintains_fn.spec x := by
  unfold spec pre post; intro _
  hax_mvcgen [maintains_fn]; simp_all

theorem maintains_fn_ref.spec.proof (x : Std.U8) : maintains_fn_ref.spec x := by
  unfold spec pre post; intro _
  hax_mvcgen [maintains_fn_ref] <;> simp_all; scalar_tac

theorem incr_ref.spec.proof (x : Std.U8) : incr_ref.spec x := by
  unfold spec pre post; intro _
  hax_mvcgen [incr_ref] <;> simp_all <;> scalar_tac

theorem quantifier.spec.proof : quantifier.spec := by
  unfold spec post
  -- The `forall` body is an extracted closure: unfold its `call` too.
  hax_mvcgen [quantifier, __19.ensures.closure.Insts.CoreOpsFunctionFnTupleU8Bool.call]
  simp_all; scalar_tac

theorem quantifier_ref.spec.proof : quantifier_ref.spec := by
  unfold spec post
  hax_mvcgen [quantifier_ref, __20.ensures.closure.Insts.CoreOpsFunctionFnTupleU8Bool.call]
  simp_all; scalar_tac

theorem Counter.get.spec.proof (self : Counter) : Counter.get.spec self := by
  unfold spec post; hax_mvcgen [Counter.get]

theorem Counter.bump.spec.proof (self : Counter) : Counter.bump.spec self := by
  unfold spec pre; intro _
  hax_mvcgen [Counter.bump]; simp_all; scalar_tac

theorem D.Insts.Anodized_exampleDoubler.double.spec.proof (x : Std.U8) :
    D.Insts.Anodized_exampleDoubler.double.spec x := by
  unfold D.Insts.Anodized_exampleDoubler.double.spec; intro _
  hax_mvcgen [D.Insts.Anodized_exampleDoubler.double] <;> simp_all; scalar_tac

theorem D.Insts.Anodized_exampleDoublerRef.double_ref.spec.proof (x : Std.U8) :
    D.Insts.Anodized_exampleDoublerRef.double_ref.spec x := by
  unfold D.Insts.Anodized_exampleDoublerRef.double_ref.spec; intro _
  hax_mvcgen [D.Insts.Anodized_exampleDoublerRef.double_ref] <;> simp_all; scalar_tac

end anodized_example
