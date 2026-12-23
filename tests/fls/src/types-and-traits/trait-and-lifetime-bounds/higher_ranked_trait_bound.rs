//! @fls: fls_vujl3fblz6x2
//! @title: A higher-ranked trait bound over a closure taking a reference
//! @feature: hrtb
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): lax-checked
//! @fstar(reason): F* cannot show that a call through a generic `Fn` bound returns the type of the bound (`Subtyping check failed`, expected `u32`, got `f_Output`): the F* library of hax does not relate `FnOnce::Output` to the return type the bound names; the functions section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend rejects the call of a closure or function value (`call of a function value through the Fn traits`); the subset section of the ProVerif input-language page.

pub fn apply_to_both<F>(f: F, a: u32, b: u32) -> u32
where
    F: for<'x> Fn(&'x u32) -> u32,
{
    f(&a) + f(&b)
}

#[hax_test::equiv]
pub fn called_at_two_lifetimes() -> bool {
    apply_to_both(|x| *x * 2, 1, 2) == 6
}
