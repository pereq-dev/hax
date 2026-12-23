//! @fls: hax_abstraction
//! @title: The Abstraction trait lifting a concrete value to its abstract model
//! @feature: abstraction
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

// The hax-lib API under test exists only in hax mode.
#![cfg(hax)]

use hax_lib::{Abstraction, int};

#[hax_lib::ensures(|result| result.lift() == x.lift() + y.lift())]
pub fn add(x: u8, y: u8) -> u16 {
    x as u16 + y as u16
}

#[hax_test::equiv]
pub fn abstracted_sum() -> bool {
    add(200, 100) == 300 && add(1, 2).lift() == int!(3)
}
