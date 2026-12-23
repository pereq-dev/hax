//! @fls: fls_asibqpe3z95h, fls_cayhj5hcuhcg, fls_b9g0r9vc4rou, fls_blyr18iao20n, fls_ryzhdpxgm7ii
//! @title: Arithmetic operators on a struct through the core::ops traits
//! @feature: operator-overloading
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

use core::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct V2 {
    pub x: i32,
    pub y: i32,
}

pub fn small(v: V2) -> bool {
    v.x > -1000 && v.x < 1000 && v.y > -1000 && v.y < 1000
}

#[hax_lib::attributes]
impl Add for V2 {
    type Output = V2;
    #[hax_lib::requires(small(self) && small(o))]
    fn add(self, o: V2) -> V2 {
        V2 {
            x: self.x + o.x,
            y: self.y + o.y,
        }
    }
}

#[hax_lib::attributes]
impl Sub for V2 {
    type Output = V2;
    #[hax_lib::requires(small(self) && small(o))]
    fn sub(self, o: V2) -> V2 {
        V2 {
            x: self.x - o.x,
            y: self.y - o.y,
        }
    }
}

#[hax_lib::attributes]
impl Mul<i32> for V2 {
    type Output = V2;
    #[hax_lib::requires(small(self) && k > -1000 && k < 1000)]
    fn mul(self, k: i32) -> V2 {
        V2 {
            x: self.x * k,
            y: self.y * k,
        }
    }
}

#[hax_test::equiv]
pub fn overloaded_operators() -> bool {
    let a = V2 { x: 1, y: 2 };
    let b = V2 { x: 3, y: 5 };
    (a + b) * 2 - a == V2 { x: 7, y: 12 }
}
