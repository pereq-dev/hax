//! @fls: fls_JWx8vQwl19Fu, fls_SziFAQsio0ab, fls_jbl9xyynjo0g
//! @title: The cfg predicates true and false and a configuration option
//! @feature: attributes-transparent
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[cfg(true)]
pub const KEPT: u32 = 1;

#[cfg(false)]
pub const KEPT: u32 = 100;

#[cfg(any(unix, not(unix)))]
pub const OPTION: u32 = 10;

#[cfg(not(any(unix, not(unix))))]
pub const OPTION: u32 = 1000;

#[hax_test::equiv]
pub fn configured_items() -> bool {
    KEPT + OPTION == 11
}
