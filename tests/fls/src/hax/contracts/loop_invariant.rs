//! @fls: hax_loop_invariant
//! @title: A loop invariant stated inside a for loop
//! @feature: loop-invariant
//! @lean(tier): supported
//! @lean(stage): extracted
//! @lean(reason): The Lean backend has no definition for `hax_lib::_internal_loop_invariant`, which `loop_invariant!` expands to (`Unknown identifier hax_lib._internal_loop_invariant`), so the extraction fails to elaborate; the contracts section of the input-language reference.
//! @fstar(tier): supported
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend rejects the closure (`Closures not supported in ProVerif`); the subset section of the ProVerif input-language page.

#[hax_lib::requires(n < 1000)]
pub fn triangle(n: u32) -> u32 {
    let mut acc = 0;
    for i in 0..n {
        hax_lib::loop_invariant!(
            |i: u32| i <= n && 2 * acc as u64 == i as u64 * i as u64 - i as u64
        );
        acc += i;
    }
    acc
}

#[hax_test::equiv]
pub fn invariant_holds() -> bool {
    triangle(5) == 10
}
