//! @fls: fls_AzuZmR9DXSQh
//! @title: A ?Sized opt-out bound allows a slice type argument
//! @feature: marker-traits
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend cannot resolve the call of the trait item `count` on a type parameter to an impl (`use of the trait item that resolves to no impl of the crate`); the subset section of the ProVerif input-language page.

#[hax_lib::attributes]
pub trait Count {
    #[hax_lib::requires(true)]
    fn count(&self) -> usize;
}

impl Count for [u8] {
    fn count(&self) -> usize {
        self.len()
    }
}

impl Count for u8 {
    fn count(&self) -> usize {
        1
    }
}

pub fn count_of<T: ?Sized + Count>(x: &T) -> usize {
    x.count()
}

#[hax_test::equiv]
pub fn sized_and_unsized_arguments() -> bool {
    let s: &[u8] = &[7, 8];
    count_of(s) == 2 && count_of(&7u8) == 1
}
