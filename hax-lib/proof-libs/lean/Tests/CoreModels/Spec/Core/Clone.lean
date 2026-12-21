module
public import CoreModels

@[expose] public section

/-! # Tests for the `core::clone` specs

Each spec is used once with a partial-correctness postcondition `⇓?`, which accepts every
failure and divergence, on unconstrained inputs, and once with a total-correctness postcondition
`⇓`, with the facts that rule out a panic in context.

The `clone` instances are abstract. A partial-correctness triple about them allows them to fail
or diverge; a total-correctness one does not. -/

open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM
open Std.Do

set_option linter.deprecated.syntax false

namespace CoreModels.Tests

/-! ## `mapM` with `clone` -/

example {T : Type} (inst : core.clone.Clone T) (l : List T)
    (hc : ∀ y, ⦃ ⌜ True ⌝ ⦄ inst.clone y ⦃ ⇓? r => ⌜ r = y ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ l.mapM inst.clone ⦃ ⇓? r => ⌜ r = l ⌝ ⦄ := by
  mvcgen [mapM_clone_spec]
  exact hc _ trivial

example {T : Type} (inst : core.clone.Clone T) (l : List T)
    (hc : ∀ y, ⦃ ⌜ True ⌝ ⦄ inst.clone y ⦃ ⇓ r => ⌜ r = y ⌝ ⦄) :
    ⦃ ⌜ True ⌝ ⦄ l.mapM inst.clone ⦃ ⇓ r => ⌜ r = l ⌝ ⦄ := by
  mvcgen [mapM_clone_spec]
  exact hc _ trivial

end CoreModels.Tests
