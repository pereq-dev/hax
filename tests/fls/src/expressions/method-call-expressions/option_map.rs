//! @fls: fls_b7i26954j1hc, fls_ljvj1f9fv085
//! @title: Method call on a core type through its model
//! @feature: core
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): unsupported
//! @proverif(stage): parsed
//! @proverif(reason): a closure is outside the ProVerif subset; the backend extracts it, and ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`); the subset section of the ProVerif input-language page.

pub fn double(x: Option<i32>) -> Option<i64> {
    x.map(|v| v as i64 * 2)
}

#[hax_test::equiv]
pub fn maps_some() -> bool {
    double(Some(21)) == Some(42)
}

#[hax_test::equiv]
pub fn maps_none() -> bool {
    double(None) == None
}
