module
public import CoreModels.MissingAeneas
public import CoreModels.Core.Funs

@[expose] public section

/-! # Specs for `core::clone` -/

namespace CoreModels

open Aeneas
open Aeneas.Std hiding namespace core alloc
open Std.Do WP RustM

set_option mvcgen.warning false
set_option linter.deprecated.syntax false

/-- Cloning every element of a list returns the list, when `clone` returns its argument. -/
theorem mapM_clone_spec {T : Type} {Q : PostCond (List T) RustM.postShape}
    (inst : core.clone.Clone T)
    (hclone : ∀ y, ⦃ ⌜ True ⌝ ⦄ inst.clone y ⦃ (fun r => ⌜ r = y ⌝, Q.2) ⦄) (l : List T)
    (hok : PostCond.ok Q l) :
    ⦃ ⌜ True ⌝ ⦄ l.mapM inst.clone ⦃ Q ⦄ := by
  induction l generalizing Q with
  | nil => mvcgen
  | cons y l ih =>
    rw [List.mapM_cons]
    mvcgen [hclone, ih]
    subst_vars
    exact hok

end CoreModels
