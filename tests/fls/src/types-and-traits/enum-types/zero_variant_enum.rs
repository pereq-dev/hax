//! @fls: fls_il9a1olqmu38, fls_gbdd37seqoab
//! @title: A zero-variant enum has no values
//! @feature: adts
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend rejects the `Err` arm, although its error type has no value (`this arm may see an Err, and goes on without returning one`); the subset section of the ProVerif input-language page.

pub enum Never {}

pub fn from_never(n: Never) -> u32 {
    match n {}
}

pub fn unwrap_or_zero(x: Result<u32, Never>) -> u32 {
    match x {
        Ok(v) => v,
        Err(n) => from_never(n),
    }
}

#[hax_test::equiv]
pub fn only_ok_is_inhabited() -> bool {
    unwrap_or_zero(Ok(3)) == 3
}
