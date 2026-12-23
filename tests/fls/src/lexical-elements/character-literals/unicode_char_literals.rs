//! @fls: fls_s76un78zyd0j, fls_vag2oy4q7d4n, fls_n8z6p6g564r2, fls_j9q9ton57rvl, fls_5v9gx22g5wPm
//! @title: Non-ASCII character literals and Unicode escapes
//! @feature: literals
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas rejects the non-ASCII character literals (`Float, string, non-ASCII chars and byte string literals are unsupported`); the types section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): extracted
//! @fstar(reason): F* finds no instance of `cast_tc char u32` in the F* library of hax (`Could not solve typeclass constraint`); the types section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn plain() -> char {
    'é'
}

pub fn unicode_escapes() -> (char, char) {
    ('\u{e9}', '\u{1F600}')
}

#[hax_test::equiv]
pub fn unicode_values() -> bool {
    let (e, s) = unicode_escapes();
    plain() as u32 == 0xE9 && e == plain() && s as u32 == 0x1F600
}
