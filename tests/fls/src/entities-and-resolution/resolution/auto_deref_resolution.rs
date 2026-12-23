//! @fls: fls_ho4kem1slcxg, fls_7le2vcdbtxbq, fls_x3alg07yd7hx, fls_4hulwazdu20i, fls_ptocwx5p25lj, fls_ygam5nisv98c, fls_1nxknwjdp0am, fls_e5a5z5yht26l, fls_pybv4krsvktv, fls_mbdS0xiNlj92
//! @title: Field and method resolution through references and Box
//! @feature: references, box
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub struct Point {
    pub x: u32,
}

impl Point {
    pub fn get(&self) -> u32 {
        self.x
    }
}

#[hax_lib::requires(p.x <= u32::MAX / 2)]
pub fn through_references(p: &&Point) -> u32 {
    p.x + p.get()
}

#[hax_lib::requires(b.x <= u32::MAX / 2)]
pub fn through_box(b: Box<Point>) -> u32 {
    b.x + b.get()
}

#[hax_test::equiv]
pub fn resolved_through_dereference() -> bool {
    let p = Point { x: 3 };
    through_references(&&p) == 6 && through_box(Box::new(Point { x: 4 })) == 8
}
