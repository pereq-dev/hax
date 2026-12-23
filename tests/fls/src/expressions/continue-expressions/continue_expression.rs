//! @fls: fls_767gv7zhqamh, fls_d0bmw8xiw5nk, fls_gvuesa5ekeif, fls_r5ke7b9n7k3s, fls_vmyuuptfnwek
//! @title: A continue expression restarting the innermost loop
//! @feature: loop-forms
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): lax-checked
//! @fstar(reason): F* cannot prove that the `while` loop terminates (`Subtyping check failed` on the fuel of `while_loop`): that needs `loop_decreases!` and a loop invariant, which would stop the Lean backend, as it has no definitions for them; the loops section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend rejects the loop (`Loops not supported in ProVerif`); the subset section of the ProVerif input-language page.

pub fn sum_odd(limit: u32) -> u32 {
    let mut i = 0;
    let mut acc = 0;
    while i < limit {
        i += 1;
        if i % 2 == 0 {
            continue;
        }
        acc += i;
    }
    acc
}

#[hax_test::equiv]
pub fn skipped_iterations() -> bool {
    sum_odd(6) == 9
}
