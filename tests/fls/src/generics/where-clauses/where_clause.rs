//! @fls: fls_3nqb7p5ifvio, fls_fhy4rsmmbvyy, fls_V4PKFqtCsAv6, fls_cslGPmVjujHD, fls_ytk74dyxuy6d
//! @title: Where clauses with type bound and lifetime bound predicates
//! @feature: generic-functions
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend cannot resolve the call of the trait item `double` on a type parameter to an impl (`use of the trait item that resolves to no impl of the crate`); the subset section of the ProVerif input-language page.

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

pub fn quarter<T>(x: T) -> T
where
    T: Half,
{
    x.half().half()
}

pub fn pick<'a, 'b, T>(x: &'a T, _y: &'b T) -> &'a T
where
    'b: 'a,
    T: Half,
{
    x
}

#[hax_test::equiv]
pub fn predicates_hold() -> bool {
    quarter(12u32) == 3 && *pick(&1u32, &2u32) == 1
}
