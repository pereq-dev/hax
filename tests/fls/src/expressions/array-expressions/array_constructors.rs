//! @fls: fls_1kj8nlc5eb8a, fls_2gto5kp9bjw8, fls_2l9objtb23zn, fls_3y69y9ga4at7, fls_5cs68nm54l31, fls_81jf78m5uga4, fls_aj6tbe54v5jl, fls_f3izbkm8607z, fls_fwtd3b10veiw, fls_guop34ayjw2, fls_izlpt6100gvk, fls_p7hcqryal5cm, fls_t52in1kkyli3, fls_wmsekin1gd2y, fls_ya9res33oxt6
//! @title: Array element constructors and array repetition constructors
//! @feature: arrays
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): typechecked
//! @fstar(reason): the guard does not reduce under `assert_norm` (`Assertion failed`): the normalizer does not reduce the operations of `FStar.Seq`, which the F* library of hax uses for arrays and slices; the control flow section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub const NINE: [u32; 9] = [42; 9];

pub fn grid() -> [[u8; 2]; 2] {
    [[1, 2], [3, 4]]
}

#[hax_lib::requires(n <= u32::MAX / 2)]
pub fn repeated(n: u32) -> [u32; 3] {
    [n * 2; 3]
}

#[hax_lib::requires(*calls < u32::MAX)]
pub fn next(calls: &mut u32) -> u32 {
    *calls += 1;
    *calls
}

#[hax_lib::requires(*calls < u32::MAX)]
pub fn empty(calls: &mut u32) -> [u32; 0] {
    [next(calls); 0]
}

#[hax_test::equiv]
pub fn constructed_arrays() -> bool {
    let g = grid();
    let mut calls = 0;
    let none = empty(&mut calls);
    NINE[8] == 42
        && NINE.len() == 9
        && g[1][0] == 3
        && repeated(5) == [10, 10, 10]
        && none.len() == 0
        && calls == 1
}
