//! @fls: fls_i5ko1t2wbgxe, fls_54d5uydc87td, fls_32fwis9pxh77, fls_2nmadhe3ismj
//! @title: Labeled break out of a nested loop
//! @feature: loop-forms
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas rejects a `break` to an outer loop (`Breaks to outer loops are not supported yet`); the loops section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): typechecked
//! @fstar(reason): F* evaluates the guard to `false` (`Assertion failed`): the hax engine makes `break 'outer` leave only the inner loop; the loops section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the backend rejects the `for` loops that update `found`, since its bounded unrolling cannot model that state reliably. See the loops section of the ProVerif manual.

pub fn first_pair_summing_to(target: i32) -> (i32, i32) {
    let mut found = (0, 0);
    'outer: for i in 0..10 {
        for j in 0..10 {
            if i + j == target {
                found = (i, j);
                break 'outer;
            }
        }
    }
    found
}

#[hax_test::equiv]
pub fn breaks_outer_loop() -> bool {
    first_pair_summing_to(5) == (0, 5)
}
