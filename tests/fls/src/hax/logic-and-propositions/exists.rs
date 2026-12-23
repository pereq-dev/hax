//! @fls: hax_exists
//! @title: Existential quantification in a postcondition
//! @feature: quantifiers
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): lax-checked
//! @fstar(reason): z3 does not find the witness of the existential in the postcondition (`Could not prove post-condition`); the logic section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[hax_lib::ensures(|result| hax_lib::exists(|i: usize| i < 4 && result[i] == 9))]
pub fn with_marker() -> [u8; 4] {
    [0, 9, 0, 0]
}

#[hax_test::equiv]
pub fn marker_present() -> bool {
    with_marker()[1] == 9
}
