//! @fls: fls_ZjJ7y9r6QQMW
//! @title: Call resolution through a reference to a closure
//! @feature: closure-traits
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): lax-checked
//! @fstar(reason): F* cannot show that a call through a generic `Fn` bound returns the type of the bound (`Subtyping check failed`, expected `u32`, got `f_Output`): the F* library of hax does not relate `FnOnce::Output` to the return type the bound names; the functions section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend rejects the call of a closure or function value (`call of a function value through the Fn traits`); the subset section of the ProVerif input-language page.

pub fn call_through_reference<F: Fn(u32) -> u32>(f: &F, x: u32) -> u32 {
    f(x)
}

#[hax_test::equiv]
pub fn resolved_through_reference() -> bool {
    call_through_reference(&|v| v + 1, 1) == 2
}
