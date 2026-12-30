//! @fls: fls_jqu2u6mdccgi
//! @title: Operands of an assignee expression evaluated in left-to-right order
//! @feature: destructuring-assignment
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): typechecked
//! @fstar(reason): the guard does not reduce under `assert_norm` (`Assertion failed`): the normalizer does not reduce the operations of `FStar.Seq`, which the F* library of hax uses for arrays and slices; the control flow section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): rejected
//! @proverif(reason): the backend rejects assignments whose indices call a potentially observable function, since the model may evaluate those calls twice or out of Rust order. Here both indices call `tick`, which updates `log`.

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
