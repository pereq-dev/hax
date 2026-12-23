//! @fls: fls_g1azfj548136
//! @title: Tuple struct definition, construction, and field access
//! @feature: adts
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub struct Point(pub i32, pub i32);

#[hax_test::equiv]
pub fn construct_and_project() -> bool {
    let p = Point(1, 2);
    p.0 + p.1 == 3
}
