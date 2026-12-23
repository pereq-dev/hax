//! @fls: fls_twhq24s8kchh, fls_w4NbA7WhZfR2, fls_ie0avzljmxfm, fls_15zdiqsm1q3p, fls_3qI8FXMsyk0f
//! @title: Shared references are read-only and Copy
//! @feature: references
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[hax_lib::requires(*a <= u32::MAX - *b)]
pub fn sum_both(a: &u32, b: &u32) -> u32 {
    *a + *b
}

#[hax_test::equiv]
pub fn copied_shared_reference() -> bool {
    let x = 4;
    let r: &u32 = &x;
    let s = r;
    sum_both(r, s) == 8
}
