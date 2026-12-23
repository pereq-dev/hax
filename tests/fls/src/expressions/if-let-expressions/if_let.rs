//! @fls: fls_4vyrufo4qdeg, fls_8fg2ufaxjkv5, fls_dsrjup2umr9, fls_ijo73wtz1sy, fls_nhngr8y850dt, fls_okVOYzTT6fBK, fls_qeho5iqiy59, fls_qfnwwvzxsl3
//! @title: If let expressions with and without an else branch
//! @feature: binding-conditionals
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub enum Shape {
    Circle(u32),
    Square(u32),
}

pub fn radius_or_zero(s: &Shape) -> u32 {
    if let Shape::Circle(r) = s { *r } else { 0 }
}

pub fn side_or_zero(s: &Shape) -> u32 {
    let mut side = 0;
    if let Shape::Square(x) = s {
        side = *x;
    }
    side
}

#[hax_test::equiv]
pub fn matched_branches() -> bool {
    let shapes = [Shape::Circle(3), Shape::Square(2), Shape::Square(5)];
    radius_or_zero(&shapes[0]) == 3
        && radius_or_zero(&shapes[1]) == 0
        && side_or_zero(&shapes[2]) == 5
        && side_or_zero(&shapes[0]) == 0
}
