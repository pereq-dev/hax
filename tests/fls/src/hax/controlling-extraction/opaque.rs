//! @fls: hax_opaque
//! @title: A function whose body is hidden from the extraction with opaque
//! @feature: opaque
//! @no-equiv: An opaque function extracts as an axiom without a definition to evaluate, so the test checks that the extraction builds.
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported

#[hax_lib::opaque]
pub fn mix(x: u32, y: u32) -> u32 {
    x.rotate_left(5) ^ y
}

pub fn use_mix(x: u32) -> u32 {
    mix(x, 1) ^ 1
}
