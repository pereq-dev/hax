//! @fls: hax_forall
//! @title: Universal quantification in a postcondition
//! @feature: quantifiers, implies-macro
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): typechecked
//! @fstar(reason): the guard does not reduce under `assert_norm` (`Assertion failed`): the normalizer does not reduce the operations of `FStar.Seq`, which the F* library of hax uses for arrays and slices; the logic section of the input-language reference.

#[hax_lib::ensures(|result| hax_lib::forall(|i: usize| hax_lib::implies!(i < 4, result[i] == 0)))]
pub fn zeroed() -> [u8; 4] {
    [0; 4]
}

#[hax_test::equiv]
pub fn all_zero() -> bool {
    zeroed() == [0, 0, 0, 0]
}
