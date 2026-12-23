//! @fls: fls_eg0orgibg98m, fls_a554v4n0khye
//! @title: The assertion macros that panic when their condition fails
//! @feature: panics
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn clamp(x: u32) -> u32 {
    let y = if x > 10 { 10 } else { x };
    assert!(y <= 10);
    assert_eq!(y + 0, y);
    assert_ne!(y, 11);
    debug_assert!(y <= x);
    if y > 10 {
        unreachable!();
    }
    y
}

#[hax_test::equiv]
pub fn assertions_hold() -> bool {
    clamp(3) == 3 && clamp(30) == 10
}
