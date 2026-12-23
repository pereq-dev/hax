//! @fls: fls_2jd0mgw4zja4, fls_350qejoq9i23, fls_50j167r4v61b, fls_5b2x5ri2w54r, fls_8cvmee9bzs40, fls_agl09ia869rk, fls_chr03xll75d, fls_nnqfkl228hjx, fls_r7ix8webgqlm, fls_ya77l2zgtilp, fls_ursc5ynymoy
//! @title: Immutable and mutable borrow expressions
//! @feature: references
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a `&mut` borrow of an expression that is not a local place (`Hax was expecting an expression of the shape &mut _`); the ownership model section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine rejects a `&mut` borrow of an expression that is not a local place (`Hax was expecting an expression of the shape &mut _`); the ownership model section of the input-language reference.

pub fn read_twice(x: &u32) -> u32 {
    *x + *x
}

pub fn set(x: &mut u32, v: u32) {
    *x = v;
}

#[hax_test::equiv]
pub fn borrows() -> bool {
    let mut answer = 42;
    let ref_answer = &answer;
    let doubled = read_twice(ref_answer);
    let mut_answer = &mut answer;
    set(mut_answer, 7);
    doubled == 84 && answer == 7
}
