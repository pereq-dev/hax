//! @fls: fls_uldh10k77sng, fls_gn3dnuxm2h8m
//! @title: Negation operators on structs through the core::ops traits
//! @feature: operator-overloading
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): extracted
//! @fstar(reason): F* finds no instance of `negation_tc t_Flag` in the F* library of hax (`Could not solve typeclass constraint`); the arithmetic section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

use core::ops::{Neg, Not};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Signed(pub i32);

impl Neg for Signed {
    type Output = Signed;
    fn neg(self) -> Signed {
        Signed(0 - self.0)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Flag(pub bool);

impl Not for Flag {
    type Output = Flag;
    fn not(self) -> Flag {
        Flag(!self.0)
    }
}

#[hax_test::equiv]
pub fn overloaded_negations() -> bool {
    -Signed(4) == Signed(-4) && !Flag(true) == Flag(false)
}
