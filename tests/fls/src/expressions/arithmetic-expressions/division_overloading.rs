//! @fls: fls_qd6ggdgq2hob, fls_k7lmxvpkxtub
//! @title: Division and remainder operators on a struct through the core::ops traits
//! @feature: operator-overloading
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

use core::ops::{Div, Rem};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct V2 {
    pub x: i32,
    pub y: i32,
}

#[hax_lib::attributes]
impl Div<i32> for V2 {
    type Output = V2;
    #[hax_lib::requires(k > 0)]
    fn div(self, k: i32) -> V2 {
        V2 {
            x: self.x / k,
            y: self.y / k,
        }
    }
}

#[hax_lib::attributes]
impl Rem<i32> for V2 {
    type Output = V2;
    #[hax_lib::requires(k > 0)]
    fn rem(self, k: i32) -> V2 {
        V2 {
            x: self.x % k,
            y: self.y % k,
        }
    }
}

#[hax_test::equiv]
pub fn overloaded_operators() -> bool {
    let v = V2 { x: 7, y: 12 };
    v / 2 == V2 { x: 3, y: 6 } && v % 5 == V2 { x: 2, y: 2 }
}
