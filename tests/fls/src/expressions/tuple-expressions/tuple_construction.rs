//! @fls: fls_581y6jq1eyn8, fls_87rp1hfwvjel, fls_k2aznqo9j49p, fls_ljz3sxmfzflm, fls_waf55yd3mpsq
//! @title: Tuple expressions with initializers evaluated left to right
//! @feature: adts
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): typechecked
//! @fstar(reason): F* evaluates the guard to `false` (`Assertion failed`): the hax engine names the results of both `&mut` calls in `(next(&mut c), next(&mut c))` `out`, so the tuple becomes `out, out`; the control flow section of the input-language reference.
//! @proverif(tier): supported

#[hax_lib::requires(*counter < u32::MAX)]
pub fn next(counter: &mut u32) -> u32 {
    *counter += 1;
    *counter
}

pub fn ordered() -> (u32, u32) {
    let mut c = 0;
    (next(&mut c), next(&mut c))
}

#[hax_test::equiv]
pub fn tuple_values() -> bool {
    let t = (1u8, true);
    ordered() == (1, 2) && t.0 == 1 && t.1
}
