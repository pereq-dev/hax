//! @fls: hax_transparent
//! @title: A function forced into the extraction with transparent
//! @feature: transparent
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported

#[hax_lib::transparent]
#[hax_lib::requires(x < u32::MAX)]
pub fn visible(x: u32) -> u32 {
    x + 1
}

#[hax_test::equiv]
pub fn transparent_body() -> bool {
    visible(1) == 2
}
