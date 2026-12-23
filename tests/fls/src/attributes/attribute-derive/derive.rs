//! @fls: fls_pjmbmj2b35y8, fls_xtty2ino4vwc, fls_d0298bmlyuu4, fls_d8spdkjzp496, fls_5u1e0lkt0ab1, fls_vidbcv25dyud
//! @title: Derived implementations of Clone, Copy, PartialEq, Eq, PartialOrd, Ord, and Default
//! @feature: macros
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): typechecked
//! @fstar(reason): the guard does not reduce under `assert_norm` (`Assertion failed`): the hax engine extracts the derived impls as assumed instances without a body; the Rust subset of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct S<T> {
    pub x: T,
    pub y: u8,
}

#[hax_test::equiv]
pub fn derived_behaviour() -> bool {
    let a = S { x: 1u32, y: 2 };
    let b = a;
    let c = a.clone();
    let d: S<u32> = Default::default();
    a == b && b == c && d.x == 0 && d < a && a >= d && a.cmp(&d) == core::cmp::Ordering::Greater
}
