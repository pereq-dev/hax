//! @fls: hax_to_prop
//! @title: A boolean lifted to a proposition with ToProp
//! @feature: to-prop
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

use hax_lib::{Prop, ToProp};

pub fn small(x: u32) -> Prop {
    (x < 100).to_prop()
}

#[hax_lib::requires(small(x))]
pub fn accept(x: u32) -> u32 {
    x + 1
}

#[hax_test::equiv]
pub fn lifted_boolean() -> bool {
    accept(41) == 42
}
