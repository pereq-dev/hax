//! @fls: fls_87jnkimc15gi, fls_2049qu3ji5x7, fls_otr3hgp8lj1q
//! @title: A const function called in a constant context and at runtime
//! @feature: constants
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[hax_lib::requires(x <= u16::MAX as u32)]
pub const fn square(x: u32) -> u32 {
    x * x
}

pub const NINE: u32 = square(3);

#[hax_test::equiv]
pub fn const_function_values() -> bool {
    NINE == 9 && square(4) == 16
}
