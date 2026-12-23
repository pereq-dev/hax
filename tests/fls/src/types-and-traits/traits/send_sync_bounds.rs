//! @fls: fls_YynbrIceKmsJ, fls_RLFIzQeAPhG6, fls_avSxO0LEka2x
//! @title: Send and Sync bounds satisfied by a plain struct
//! @feature: marker-traits
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub struct Pair {
    pub a: u32,
    pub b: u32,
}

pub fn through<T: Send + Sync>(p: T) -> T {
    p
}

#[hax_test::equiv]
pub fn bounds_are_transparent() -> bool {
    let p = through(Pair { a: 1, b: 2 });
    p.a + p.b == 3
}
