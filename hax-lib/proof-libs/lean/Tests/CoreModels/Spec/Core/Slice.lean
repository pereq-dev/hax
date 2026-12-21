module
public import CoreModels

@[expose] public section

/-! # Tests for the slice specs

Each spec is used once with a partial-correctness postcondition `⇓?`, which accepts every
failure and divergence, on unconstrained inputs, and once with a total-correctness postcondition
`⇓`, with the facts that rule out a panic in context. -/

open CoreModels Aeneas
open Aeneas.Std hiding namespace core alloc
open RustM
open Std.Do

set_option linter.deprecated.syntax false

namespace CoreModels.Tests

/-! ## Range indexing -/

example {T : Type} (s : Slice T) (r : core.ops.range.Range Usize) :
    ⦃ ⌜ True ⌝ ⦄
    core.Shared0Slice.Insts.CoreOpsIndexIndexRangeUsizeSlice.index s r
    ⦃ ⇓? r' => ⌜ r'.val.length ≤ s.val.length ⌝ ⦄ := by
  mvcgen
  omega

example {T : Type} (s : Slice T) (r : core.ops.range.Range Usize)
    (h0 : r.start.val ≤ r.end.val) (h1 : r.end.val ≤ s.val.length) :
    ⦃ ⌜ True ⌝ ⦄
    core.Shared0Slice.Insts.CoreOpsIndexIndexRangeUsizeSlice.index s r
    ⦃ ⇓ r' => ⌜ r'.val.length = r.end.val - r.start.val ⌝ ⦄ := by
  mvcgen
  · omega
  · omega

end CoreModels.Tests
