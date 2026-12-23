//! @fls: fls_ftvua2hlvr08, fls_5gl67ftc3m21, fls_nsny832ap4v1, fls_26Xgem831Nqg, fls_Im7miUSS87xs
//! @title: A slice as a view into an array
//! @feature: slices
//! @lean(tier): supported
//! @fstar(tier): supported

#[hax_lib::requires(xs.len() > 0)]
pub fn ends(xs: &[u32]) -> (u32, u32) {
    (xs[0], xs[xs.len() - 1])
}

#[hax_test::equiv]
pub fn ends_of_slice() -> bool {
    let a = [1u32, 2, 3, 4];
    let s: &[u32] = &a[1..3];
    s.len() == 2 && ends(s) == (2, 3) && ends(&a) == (1, 4)
}
