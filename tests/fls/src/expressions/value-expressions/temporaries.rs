//! @fls: fls_7q4hrt6yfr9b, fls_8uhfwqurbyqf, fls_pB6xlp4uAg37
//! @title: Value expressions evaluated as temporaries in a place context
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[hax_lib::requires(x < 1000)]
pub fn square_plus_one(x: u32) -> u32 {
    let r: &u32 = &(x * x);
    *r + 1
}

pub fn first_of_temporary() -> u32 {
    [3u32, 4][0]
}

#[hax_test::equiv]
pub fn temporaries_hold_values() -> bool {
    square_plus_one(3) == 10 && first_of_temporary() == 3
}
