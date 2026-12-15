//! @off: lean, coq, ssprove, proverif, legacy-lean
//! @cli: into fstar --interfaces '+**'

pub fn distinct_binders(l·: u8, l_: u8) -> (u8, u8) {
    (l·, l_)
}

pub fn nested_binding(l·: u8, value: u8) -> (u8, u8) {
    let l_ = value;
    (l·, l_)
}

pub fn unicode_identifiers(é: u8, aͅ: u8, 中: u8) -> (u8, u8, u8) {
    (é, aͅ, 中)
}
