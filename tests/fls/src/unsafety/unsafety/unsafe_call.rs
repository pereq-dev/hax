//! @fls: fls_8kqo952gjhaf, fls_pfhmcafsjyf7, fls_ljocmnaz2m49, fls_jb6krd90tjmc
//! @title: A call of an unsafe function without unsafe operations, inside an unsafe block
//! @feature: unsafe-qualifier
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend rejects the `unsafe` block (`a node of kind [Unsafe] have been found`); the outside-the-value-model section of the input-language reference.

#[hax_lib::requires(x <= u32::MAX / 2)]
pub unsafe fn double(x: u32) -> u32 {
    x * 2
}

#[hax_lib::requires(x <= u32::MAX / 2)]
pub fn twice(x: u32) -> u32 {
    unsafe { double(x) }
}

#[hax_test::equiv]
pub fn called() -> bool {
    twice(4) == 8
}
