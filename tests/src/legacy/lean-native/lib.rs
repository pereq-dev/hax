//! @off: fstar, lean, coq, ssprove, proverif
//! Compiled and run natively by `tests/verify/lean/native`.
#![allow(dead_code)]

#[allow(unconditional_recursion)]
fn spin(n: u8) -> bool {
    spin(n)
}

/// A closed right operand of `||` is not evaluated when the left one holds.
pub fn closed_or(flag: bool) -> bool {
    flag || spin(0)
}

/// A closed right operand of `&&` is not evaluated when the left one does not
/// hold.
pub fn closed_and(flag: bool) -> bool {
    flag && spin(0)
}
