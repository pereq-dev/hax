//! @fls: hax_debug_assert
//! @title: A debug assertion with hax_lib::debug_assert, which disappears from the model
//! @feature: hax-assert
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[hax_lib::requires(x <= u32::MAX / 2)]
pub fn double(x: u32) -> u32 {
    let y = x * 2;
    hax_lib::debug_assert!(y % 2 == 0);
    y
}

#[hax_test::equiv]
pub fn debug_asserted_program_point() -> bool {
    double(21) == 42
}
