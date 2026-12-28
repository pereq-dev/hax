module
public import CoreModels.MissingAeneas
public import CoreModels.Core.Funs

@[expose] public section

/-! # Specs for `core::clone` -/

namespace CoreModels

open Aeneas
open Aeneas.Std hiding namespace core alloc
open _root_.Std.WP WP RustM

set_option experimental.vcgen true

/-- Cloning every element of a list returns the list, when `clone` returns its argument. -/
theorem mapM_clone_spec {T : Type} {Q : List T → Prop} {E : RustM.EPosts}
    (inst : core.clone.Clone T)
    (hclone : ∀ y, ⦃ True ⦄ inst.clone y ⦃ fun r => r = y; E ⦄) (l : List T)
    (hok : Q l) :
    ⦃ True ⦄ l.mapM inst.clone ⦃ Q; E ⦄ := by
  induction l generalizing Q with
  | nil =>
    rw [List.mapM_nil]
    vcgen
    exact hok
  | cons y l ih =>
    rw [List.mapM_cons]
    vcgen [hclone, ih]
    subst_vars
    exact hok

end CoreModels
