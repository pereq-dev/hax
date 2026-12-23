//! @fls: hax_to_int
//! @title: Machine integers lifted to mathematical integers with ToInt
//! @feature: int
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

use hax_lib::{ToInt, int};

#[hax_lib::requires(x.to_int() * int!(2) <= int!(255))]
pub fn double(x: u8) -> u8 {
    x * 2
}

#[hax_test::equiv]
pub fn lifted_operand() -> bool {
    double(21) == 42
}
