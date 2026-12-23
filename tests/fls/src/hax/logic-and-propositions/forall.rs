//! @fls: hax_forall
//! @title: Universal quantification in a postcondition
//! @feature: quantifiers, implies-macro
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): typechecked
//! @fstar(reason): the guard does not reduce under `assert_norm` (`Assertion failed`): the normalizer does not reduce the operations of `FStar.Seq`, which the F* library of hax uses for arrays and slices; the logic section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[hax_lib::ensures(|result| hax_lib::forall(|i: usize| hax_lib::implies!(i < 4, result[i] == 0)))]
pub fn zeroed() -> [u8; 4] {
    [0; 4]
}

#[hax_test::equiv]
pub fn all_zero() -> bool {
    zeroed() == [0, 0, 0, 0]
}
