//! @fls: fls_xsdmun5uqy4c, fls_ls7ymvgd5kfa, fls_bsh7qsyvox21, fls_w4b97ewwnql
//! @title: Raw identifiers spelling a strict and a reserved keyword
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): extracted
//! @fstar(reason): the hax engine prints the raw identifier `r#match` as is, which F* cannot parse (`Syntax error`); the types section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn r#match(r#type: u32) -> u32 {
    r#type + 1
}

pub fn r#abstract() -> u32 {
    2
}

#[hax_test::equiv]
pub fn raw_identifiers_name_items() -> bool {
    r#match(1) + r#abstract() == 4
}
