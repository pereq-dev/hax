//! @fls: hax_assert
//! @title: A boolean assertion carried into the model with hax_lib::assert
//! @feature: hax-assert
//! @lean(tier): supported
//! @lean(stage): extracted
//! @lean(reason): The Lean backend has no definition for `hax_lib::assert` (`Unknown identifier hax_lib.assert`), so the extraction fails to elaborate (hax#2430); the logic section of the input-language reference.
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn clamp(x: u32) -> u32 {
    let y = if x > 10 { 10 } else { x };
    hax_lib::assert!(y <= 10);
    y
}

#[hax_test::equiv]
pub fn asserted_program_point() -> bool {
    clamp(3) == 3 && clamp(30) == 10
}
