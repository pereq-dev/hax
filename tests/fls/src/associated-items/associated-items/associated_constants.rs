//! @fls: fls_5y6ae0xqux57, fls_x564isbhobym, fls_l3iwn56n1uz8
//! @title: Associated constants in a trait with a default, an implementation, and an inherent implementation
//! @feature: associated-constants
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a trait item with a default (`a node of kind [Trait_item_default] have been found`); the traits section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend cannot resolve the call of the trait item `MAX` on a type parameter to an impl (`use of the trait item that resolves to no impl of the crate`); the subset section of the ProVerif input-language page.

pub trait Limits {
    const MAX: u32;
    const MIN: u32 = 0;
}

pub struct Small;

impl Limits for Small {
    const MAX: u32 = 9;
}

impl Small {
    pub const SIZE: u32 = 2;
}

pub fn span<T: Limits>() -> u32 {
    T::MAX - T::MIN
}

#[hax_test::equiv]
pub fn constant_values() -> bool {
    span::<Small>() == 9 && Small::SIZE == 2 && <Small as Limits>::MIN == 0
}
