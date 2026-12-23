//! @fls: hax_decreases
//! @title: A termination measure for a recursive function stated with decreases
//! @feature: decreases, recursion
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): lax-checked
//! @fstar(reason): F* cannot prove that the recursive call terminates (`Could not prove termination of this recursive call`): the engine passes the `u32` measure to F* as is, which F* does not order, instead of its value as a natural number; the loops section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): ProVerif has no recursive functions, so the backend rejects the recursive function (`ProVerif has no recursive functions`); the subset section of the ProVerif input-language page.

#[hax_lib::requires(n < 1000)]
#[hax_lib::decreases(n)]
pub fn sum_to(n: u32) -> u32 {
    if n == 0 { 0 } else { n + sum_to(n - 1) }
}

#[hax_test::equiv]
pub fn recursion_terminates() -> bool {
    sum_to(4) == 10
}
