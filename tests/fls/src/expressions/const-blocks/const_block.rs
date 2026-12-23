//! @fls: fls_0lcunL4bo8ka, fls_2i7TD7VoQk4B, fls_veEGzEbpT4ny, fls_wuwb0SnpP6Zu
//! @title: A const block expression evaluated statically
//! @feature: constants
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a `const` block (`ConstBlock`); the control flow section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine rejects a `const` block (`ConstBlock`); the control flow section of the input-language reference.

pub fn bits() -> u32 {
    let shifted = const { 1u32 << 4 };
    let bytes: u32 = const { u32::BITS / 8 };
    shifted + bytes
}

#[hax_test::equiv]
pub fn const_block_values() -> bool {
    bits() == 20
}
