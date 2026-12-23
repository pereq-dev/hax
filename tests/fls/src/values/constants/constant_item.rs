//! @fls: fls_5o5iu4j8in4l, fls_ndmfqxjpvsqy, fls_ndobth7s92if, fls_xezt9hl069h4, fls_buyaqara7am4
//! @title: Constant items substituted by their values
//! @feature: constants
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub const LIMIT: u32 = 3 * 4;
pub const NAMES: [u8; 2] = [1, 2];

pub fn twice_limit() -> u32 {
    LIMIT + LIMIT
}

#[hax_test::equiv]
pub fn substituted_values() -> bool {
    twice_limit() == 24 && NAMES[1] == 2
}
