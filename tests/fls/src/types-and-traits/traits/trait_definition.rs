//! @fls: fls_tani6lesan9u, fls_PiAR1B26SoZV, fls_Y28596CVBzDG, fls_AdbbUZZgMEsQ
//! @title: A trait with a method using Self, implemented by a local type
//! @feature: trait-impls
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub trait Scale {
    fn scale(self, k: u32) -> Self;
}

pub struct Meters(pub u32);

#[hax_lib::attributes]
impl Scale for Meters {
    #[hax_lib::requires(self.0 < 1000 && k < 1000)]
    fn scale(self, k: u32) -> Self {
        Meters(self.0 * k)
    }
}

#[hax_test::equiv]
pub fn scaled() -> bool {
    Meters(3).scale(4).0 == 12
}
