//! @fls: hax_concretization
//! @title: The Concretization trait lowering an abstract value to a machine integer
//! @feature: abstraction
//! @lean(tier): supported
//! @lean(stage): extracted
//! @lean(reason): The Lean model of `hax_lib::Int` has no `Concretization` instance for `u16` (`Unknown constant hax_lib.int.Int.Insts.Hax_libAbstractionConcretizationU16.concretize`), so the extraction fails to elaborate; the refinement section of the input-language reference.
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

// The hax-lib API under test exists only in hax mode.
#![cfg(hax)]

use hax_lib::{Abstraction, Concretization, int};

#[hax_lib::requires(x < u16::MAX)]
pub fn round_trip(x: u16) -> u16 {
    let abstract_value = x.lift() + int!(1);
    let back: u16 = abstract_value.concretize();
    back
}

#[hax_test::equiv]
pub fn concretized_value() -> bool {
    round_trip(41) == 42
}
