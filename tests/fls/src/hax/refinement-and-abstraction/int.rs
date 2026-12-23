//! @fls: hax_int
//! @title: Mathematical integers built with the int literal macro
//! @feature: int
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

// The hax-lib API under test exists only in hax mode.
#![cfg(hax)]

use hax_lib::{Abstraction, Int, int};

pub fn big_sum() -> Int {
    int!(340282366920938463463374607431768211455) + int!(1)
}

#[hax_lib::requires(x.lift() + int!(1) <= int!(255))]
pub fn increment(x: u8) -> u8 {
    x + 1
}

#[hax_test::equiv]
pub fn mathematical_integers() -> bool {
    increment(41) == 42 && big_sum() > int!(0)
}
