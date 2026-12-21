module
public import CoreModels

@[expose] public section

/-! # Tests for the array specs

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

example {T : Type} {N : Usize} (a : Std.Array T N) (r : core.ops.range.Range Usize) :
    ⦃ ⌜ True ⌝ ⦄
    core.Array.Insts.CoreOpsIndexIndex.index
      (core.Shared0Slice.Insts.CoreOpsIndexIndexRangeUsizeSlice T) a r
    ⦃ ⇓? r' => ⌜ r'.val.length ≤ N.val ⌝ ⦄ := by
  mvcgen
  omega

example {T : Type} {N : Usize} (a : Std.Array T N) (r : core.ops.range.Range Usize)
    (h0 : r.start.val ≤ r.end.val) (h1 : r.end.val ≤ N.val) :
    ⦃ ⌜ True ⌝ ⦄
    core.Array.Insts.CoreOpsIndexIndex.index
      (core.Shared0Slice.Insts.CoreOpsIndexIndexRangeUsizeSlice T) a r
    ⦃ ⇓ r' => ⌜ r'.val.length = r.end.val - r.start.val ⌝ ⦄ := by
  mvcgen
  · omega
  · omega

end CoreModels.Tests
