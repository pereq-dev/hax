//! @fls: fls_g1azfj548136, fls_0yaYKnFrJkhG
//! @title: Record struct definition, construction, and field access
//! @feature: adts
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[hax_lib::requires(p.x > -1000 && p.x < 1000 && p.y > -1000 && p.y < 1000)]
pub fn manhattan(p: &Point) -> i32 {
    p.x.abs() + p.y.abs()
}

#[hax_test::equiv]
pub fn construct_and_read_fields() -> bool {
    let p = Point { x: -3, y: 4 };
    manhattan(&p) == 7
}
