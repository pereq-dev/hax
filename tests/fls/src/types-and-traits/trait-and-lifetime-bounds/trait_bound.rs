//! @fls: fls_5g508z6c7q5f, fls_knut10hoz6wc
//! @title: A trait bound on a type parameter
//! @feature: generic-functions
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend cannot resolve the call of the trait item `half` on a type parameter to an impl (`use of the trait item that resolves to no impl of the crate`); the subset section of the ProVerif input-language page.

#[hax_lib::attributes]
pub trait Half {
    #[hax_lib::requires(true)]
    fn half(&self) -> Self;
}

impl Half for u32 {
    fn half(&self) -> u32 {
        *self / 2
    }
}

pub fn quarter<T: Half>(x: T) -> T {
    x.half().half()
}

pub fn quarter_where<T>(x: T) -> T
where
    T: Half,
{
    x.half().half()
}

#[hax_test::equiv]
pub fn bounded_calls() -> bool {
    quarter(20u32) == 5 && quarter_where(8u32) == 2
}
