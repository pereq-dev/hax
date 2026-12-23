//! @fls: hax_include
//! @title: An item selected for extraction with include
//! @feature: include
//! @lean(tier): supported
//! @fstar(tier): supported

#[hax_lib::include]
#[hax_lib::requires(x <= u32::MAX / 3)]
pub fn included(x: u32) -> u32 {
    x * 3
}

#[hax_test::equiv]
pub fn included_item() -> bool {
    included(2) == 6
}
