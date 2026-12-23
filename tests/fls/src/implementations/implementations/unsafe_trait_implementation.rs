//! @fls: fls_8pwr7ibvhmhu
//! @title: An unsafe trait implementation
//! @feature: unsafe-qualifier
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend rejects the `unsafe` trait (`a node of kind [Unsafe] have been found`); the outside-the-value-model section of the input-language reference.

pub unsafe trait Width {
    fn width(&self) -> u32;
}

unsafe impl Width for u8 {
    fn width(&self) -> u32 {
        8
    }
}

#[hax_test::equiv]
pub fn unsafe_implemented_trait() -> bool {
    0u8.width() == 8
}
