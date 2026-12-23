//! @fls: hax_assume
//! @title: A hypothesis introduced without proof with assume
//! @feature: assume
//! @lean(tier): supported
//! @lean(stage): extracted
//! @lean(reason): The Lean backend has no definition for `hax_lib::assume` (`Unknown identifier hax_lib.assume`), so the extraction fails to elaborate (hax#2430); the logic section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): extracted
//! @fstar(reason): the F* library of hax has no `impl_Prop__from_bool` in `Hax_lib.Prop` (`Identifier not found`); the logic section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn half(x: u32) -> u32 {
    hax_lib::assume!(hax_lib::Prop::from_bool(x % 2 == 0));
    x / 2
}

#[hax_test::equiv]
pub fn assumed_hypothesis() -> bool {
    half(8) == 4
}
