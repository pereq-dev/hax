//! @fls: fls_nskmnzq95yqm
//! @title: Reading a union field
//! @feature: union
//! @lean(tier): unsupported
//! @lean(stage): aeneas-rejected
//! @lean(reason): The value-model boundary of the input-language reference: overlapping union fields have no single value representation, and every read is unsafe.
//! @fstar(tier): unsupported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine fails on the union (`Explicit_def_id: an invariant has been broken`); the outside-the-value-model section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine fails on the union (`Explicit_def_id: an invariant has been broken`); the outside-the-value-model section of the input-language reference.

pub union IntOrBytes {
    pub n: u32,
    pub bytes: [u8; 4],
}

pub fn low_byte(n: u32) -> u8 {
    let u = IntOrBytes { n };
    unsafe { u.bytes[0] }
}

#[hax_test::equiv]
pub fn low_byte_of_one() -> bool {
    low_byte(1) == 1 || low_byte(1) == 0
}
