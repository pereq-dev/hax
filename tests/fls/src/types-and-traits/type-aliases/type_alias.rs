//! @fls: fls_bibigic4jjad
//! @title: A type alias substituted by the type it names
//! @feature: type-aliases
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub type Pair = (u32, u32);
pub type Grid<T> = [[T; 2]; 2];

pub fn swap(p: Pair) -> Pair {
    (p.1, p.0)
}

#[hax_lib::requires(g[0][0] <= u32::MAX - g[1][1])]
pub fn trace(g: Grid<u32>) -> u32 {
    g[0][0] + g[1][1]
}

#[hax_test::equiv]
pub fn alias_is_transparent() -> bool {
    swap((1, 2)) == (2, 1) && trace([[1, 2], [3, 4]]) == 5
}
