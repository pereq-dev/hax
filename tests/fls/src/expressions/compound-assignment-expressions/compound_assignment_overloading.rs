//! @fls: fls_3bu3g8o5nopc, fls_ngimpabunzis, fls_ijfmnnrdlu8n, fls_8j408kckzzud, fls_4sbpfi12frwe, fls_n5ds6ydgckvo, fls_xjdu0y1slsg9
//! @title: Compound assignment on a struct through AddAssign and SubAssign
//! @feature: operator-overloading
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

use core::ops::{AddAssign, SubAssign};

pub struct Acc(pub i32);

#[hax_lib::attributes]
impl AddAssign<i32> for Acc {
    #[hax_lib::requires(self.0 > -1000 && self.0 < 1000 && k > -1000 && k < 1000)]
    fn add_assign(&mut self, k: i32) {
        self.0 += k;
    }
}

#[hax_lib::attributes]
impl SubAssign<i32> for Acc {
    #[hax_lib::requires(self.0 > -1000 && self.0 < 1000 && k > -1000 && k < 1000)]
    fn sub_assign(&mut self, k: i32) {
        self.0 -= k;
    }
}

#[hax_test::equiv]
pub fn overloaded_compound_assignment() -> bool {
    let mut a = Acc(1);
    a += 5;
    a -= 2;
    a.0 == 4
}
