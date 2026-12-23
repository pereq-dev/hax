//! @fls: fls_8obn3dtzpe5f, fls_nayisy85kyq2, fls_qsbnl11be35s
//! @title: Line comments and nested block comments that hide code
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn sum() -> u32 {
    // + 100
    1 /* + 100 */ + 2 /* outer /* + 100 */
    + 100 */
}

#[hax_test::equiv]
pub fn comments_are_ignored() -> bool {
    sum() == 3
}
