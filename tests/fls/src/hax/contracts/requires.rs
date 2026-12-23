//! @fls: hax_requires
//! @title: A precondition stated with requires
//! @feature: requires
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[hax_lib::requires(divisor != 0)]
pub fn divide(dividend: u32, divisor: u32) -> u32 {
    dividend / divisor
}

#[hax_test::equiv]
pub fn precondition_holds_at_the_call() -> bool {
    divide(9, 3) == 3
}
