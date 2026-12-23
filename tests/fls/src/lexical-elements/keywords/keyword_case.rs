//! @fls: fls_dti0uu7rz81w, fls_sxg1o4oxql51, fls_bsh7qsyvox21
//! @title: Capitalized spellings of keywords as ordinary identifiers
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[allow(non_snake_case)]
pub fn capitalized() -> u32 {
    let Loop = 1;
    let Match = 2;
    let While = 3;
    Loop + Match + While
}

#[hax_test::equiv]
pub fn keywords_are_case_sensitive() -> bool {
    capitalized() == 6
}
