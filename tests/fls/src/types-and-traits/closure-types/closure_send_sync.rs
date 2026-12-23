//! @fls: fls_2nuhy0ujgq18, fls_5jh07heok8sy
//! @title: A closure whose captures are Send and Sync satisfies Send and Sync bounds
//! @feature: closures, marker-traits
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): lax-checked
//! @fstar(reason): F* cannot show that a call through a generic `Fn` bound returns the type of the bound (`Subtyping check failed`, expected `u32`, got `f_Output`): the F* library of hax does not relate `FnOnce::Output` to the return type the bound names; the functions section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend rejects the call of a closure or function value (`call of a function value through the Fn traits`); the subset section of the ProVerif input-language page.

pub fn apply_shared<F: Fn(u32) -> u32 + Send + Sync>(f: F, x: u32) -> u32 {
    f(x)
}

#[hax_test::equiv]
pub fn closure_is_send_and_sync() -> bool {
    let offset = 3;
    apply_shared(|x| x + offset, 4) == 7
}
