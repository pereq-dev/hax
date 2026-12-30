//! @fls: fls_fU91m6DCB0ip, fls_cmBVodJMjZi7, fls_rpedapxnv8w3, fls_2ulbzmuuny3g
//! @title: A loop without a break as a diverging expression
//! @feature: never
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas rejects a loop without a break (`(Infinite) loops which do not contain breaks are not supported yet`); the loops section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a `loop`, `while`, or `while let` loop it has no F* encoding for (`Unhandled loop kind`); the loops section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): rejected
//! @proverif(reason): the backend now extracts the expression that diverges before ending the trace. The ProVerif printer rejects the `loop {}` in the `None` arm (`Loops not supported in ProVerif`).

pub fn value_or_hang(x: Option<u32>) -> u32 {
    match x {
        Some(v) => v,
        None => loop {},
    }
}

#[hax_test::equiv]
pub fn present_value() -> bool {
    value_or_hang(Some(3)) == 3
}
