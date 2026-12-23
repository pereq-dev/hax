//! @fls: fls_1dvo1epstrdv
//! @title: A parenthesized type in a type ascription
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[allow(unused_parens)]
#[hax_lib::requires(pair.0 <= u32::MAX - pair.1)]
pub fn sum(pair: ((u32), u32)) -> (u32) {
    pair.0 + pair.1
}

#[hax_test::equiv]
pub fn parentheses_do_not_change_the_type() -> bool {
    sum((1, 2)) == 3
}
