//! @fls: fls_8QGbl2SBU3R0, fls_xkyj83mcb9d5
//! @title: Shift operators on a struct through the core::ops traits
//! @feature: operator-overloading
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

use core::ops::{Shl, Shr};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Bits(pub u32);

#[hax_lib::attributes]
impl Shl<u32> for Bits {
    type Output = Bits;
    #[hax_lib::requires(n < 32)]
    fn shl(self, n: u32) -> Bits {
        Bits(self.0 << n)
    }
}

#[hax_lib::attributes]
impl Shr<u32> for Bits {
    type Output = Bits;
    #[hax_lib::requires(n < 32)]
    fn shr(self, n: u32) -> Bits {
        Bits(self.0 >> n)
    }
}

#[hax_test::equiv]
pub fn overloaded_shifts() -> bool {
    (Bits(3) << 2) >> 1 == Bits(6)
}
