//! @fls: fls_s7bf7tf9206d, fls_930o6urn669w, fls_z7ufiqqujgdh, fls_f0n4g5uky9tp, fls_r3p4din7rjz8, fls_tvn08dtuilue, fls_92tqo8uas8kd, fls_bxucstrfcco8, fls_xk7lb2g02sy7, fls_n3737i320qum
//! @title: The inline attribute with and without a hint
//! @feature: attributes-transparent
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[inline]
#[hax_lib::requires(x < u32::MAX)]
pub fn plain(x: u32) -> u32 {
    x + 1
}

#[inline(always)]
#[hax_lib::requires(x <= u32::MAX / 2)]
pub fn always(x: u32) -> u32 {
    x * 2
}

#[inline(never)]
#[hax_lib::requires(x > 0)]
pub fn never(x: u32) -> u32 {
    x - 1
}

#[hax_test::equiv]
pub fn inlining_is_transparent() -> bool {
    never(always(plain(4))) == 9
}
