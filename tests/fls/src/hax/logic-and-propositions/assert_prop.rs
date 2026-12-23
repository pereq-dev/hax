//! @fls: hax_assert_prop
//! @title: A proposition to prove at a program point stated with assert_prop
//! @feature: assert-prop
//! @lean(tier): supported
//! @lean(stage): extracted
//! @lean(reason): The Lean backend has no definition for `hax_lib::assert_prop` (`Unknown identifier hax_lib.assert_prop`), so the extraction fails to elaborate (hax#2430); the logic section of the input-language reference.
//! @fstar(tier): supported

#[hax_lib::requires(xs[0] < 1000 && xs[1] < 1000 && xs[2] < 1000)]
pub fn checked_sum(xs: &[u32; 3]) -> u32 {
    let total = xs[0] + xs[1] + xs[2];
    hax_lib::assert_prop!(xs[0] <= total && xs[1] <= total && xs[2] <= total);
    total
}

#[hax_test::equiv]
pub fn proposition_recorded() -> bool {
    checked_sum(&[1, 2, 3]) == 6
}
