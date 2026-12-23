//! @fls: fls_jqu2u6mdccgi
//! @title: Operands of an assignee expression evaluated in left-to-right order
//! @feature: destructuring-assignment
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): typechecked
//! @fstar(reason): the guard does not reduce under `assert_norm` (`Assertion failed`): the normalizer does not reduce the operations of `FStar.Seq`, which the F* library of hax uses for arrays and slices; the control flow section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

/// Appends the digit `d` to `log`, which records the order of the calls.
#[hax_lib::requires(*log < 1000 && d < 10)]
pub fn tick(log: &mut u32, d: usize) -> usize {
    *log = *log * 10 + d as u32;
    d
}

pub fn assign() -> (u32, [u32; 3], [u32; 3]) {
    let mut log = 0;
    let mut xs = [0; 3];
    let mut ys = [0; 3];
    (xs[tick(&mut log, 1)], ys[tick(&mut log, 2)]) = (5, 6);
    (log, xs, ys)
}

#[hax_test::equiv]
pub fn left_operand_first() -> bool {
    let (log, xs, ys) = assign();
    log == 12 && xs == [0, 5, 0] && ys == [0, 0, 6]
}
