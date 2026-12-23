//! @fls: fls_fx7b3qv3ghca, fls_r8nqxry2dlww, fls_9vjijqi9w8wn
//! @title: Fixed-size array type with a constant size operand
//! @feature: arrays
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): typechecked
//! @fstar(reason): the guard does not reduce under `assert_norm` (`Assertion failed`): the normalizer does not reduce the operations of `FStar.Seq`, which the F* library of hax uses for arrays and slices; the types section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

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
