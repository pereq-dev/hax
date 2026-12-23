//! @fls: fls_ry3an0mwb63g, fls_47x0ep8of8wr, fls_yopmjbnw8tbl, fls_a2utf0tmuhy4, fls_eIHc8Y9fBtr0
//! @title: A trait implementation for a struct and for a primitive type
//! @feature: trait-impls
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[hax_lib::attributes]
pub trait Area {
    #[hax_lib::requires(true)]
    fn area(&self) -> u32;
}

pub struct Rect(pub u16, pub u16);

impl Area for Rect {
    fn area(&self) -> u32 {
        self.0 as u32 * self.1 as u32
    }
}

impl Area for u32 {
    fn area(&self) -> u32 {
        *self
    }
}

pub fn larger(a: &Rect, b: &u32) -> u32 {
    let (x, y) = (a.area(), b.area());
    if x > y { x } else { y }
}

#[hax_test::equiv]
pub fn implemented_trait() -> bool {
    larger(&Rect(2, 3), &4u32) == 6
}
