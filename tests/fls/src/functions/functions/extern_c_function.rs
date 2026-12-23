//! @fls: fls_87jnkimc15gi, fls_owdlsaaygtho
//! @title: A safe function with the extern "C" qualifier
//! @feature: abi
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[hax_lib::requires(a <= u32::MAX - b)]
pub extern "C" fn add(a: u32, b: u32) -> u32 {
    a + b
}

#[hax_test::equiv]
pub fn abi_is_erased() -> bool {
    add(2, 3) == 5
}
