//! @fls: fls_udn9lyf3m0z6, fls_yvkdcs4pmxjf, fls_n570za6a9nqd, fls_3h5vr7xk2rrt, fls_tms5r9f5ogcb, fls_bysv5r7iuf5j, fls_3BGncWvMumEt, fls_uf0sg25awre6, fls_o7cqfdnr253y, fls_ap85svxyuhvg
//! @title: Borrows of literal constant expressions promoted to 'static
//! @feature: constants
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn defaults() -> &'static [u32] {
    &[1, 2, 3]
}

pub fn answer() -> &'static u32 {
    &42
}

#[hax_test::equiv]
pub fn promoted_values() -> bool {
    defaults()[2] == 3 && *answer() == 42
}
