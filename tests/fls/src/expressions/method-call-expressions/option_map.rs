//! @fls: fls_b7i26954j1hc, fls_ljvj1f9fv085
//! @title: Method call on a core type through its model
//! @feature: core
//! @lean(tier): supported
//! @fstar(tier): supported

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
