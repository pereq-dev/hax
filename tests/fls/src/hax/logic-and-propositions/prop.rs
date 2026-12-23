//! @fls: hax_prop
//! @title: Propositions combined with the Prop connectives
//! @feature: prop, connectives
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported

use hax_lib::Prop;

pub fn in_range(x: u32) -> Prop {
    let lower: Prop = (x >= 10).into();
    let upper: Prop = (x <= 20).into();
    lower.and(upper).or(x == 0).and(!(x == 15))
}

#[hax_lib::requires(in_range(x))]
pub fn accept(x: u32) -> u32 {
    x
}

#[hax_test::equiv]
pub fn propositions_compose() -> bool {
    accept(12) == 12 && accept(0) == 0
}
