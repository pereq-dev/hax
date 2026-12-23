//! @fls: fls_gbdd37seqoab, fls_wQTFwl88VujQ
//! @title: Enum with unit, tuple, and record variants
//! @feature: adts
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub enum Shape {
    Empty,
    Circle(u32),
    Rect { w: u32, h: u32 },
}

#[hax_lib::requires(match s {
    Shape::Empty => true,
    Shape::Circle(r) => *r < 1000,
    Shape::Rect { w, h } => *w < 1000 && *h < 1000,
})]
pub fn area(s: &Shape) -> u32 {
    match s {
        Shape::Empty => 0,
        Shape::Circle(r) => 3 * *r * *r,
        Shape::Rect { w, h } => *w * *h,
    }
}

#[hax_test::equiv]
pub fn areas() -> bool {
    area(&Shape::Empty) == 0
        && area(&Shape::Circle(2)) == 12
        && area(&Shape::Rect { w: 3, h: 4 }) == 12
}
