//! @fls: fls_fx7b3qv3ghca, fls_r8nqxry2dlww, fls_9vjijqi9w8wn
//! @title: Fixed-size array type with a constant size operand
//! @feature: arrays
//! @lean(tier): supported

pub const LEN: usize = 4;

pub fn squares() -> [u32; LEN] {
    let mut a: [u32; LEN] = [0; LEN];
    a[1] = 1;
    a[2] = 2 * 2;
    a[3] = 3 * 3;
    a
}

#[hax_test::equiv]
pub fn array_of_squares() -> bool {
    squares() == [0, 1, 4, 9]
}
