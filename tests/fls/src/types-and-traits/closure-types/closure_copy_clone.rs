//! @fls: fls_63jqtyw0rz8c, fls_3c4g9njja5s5, fls_bsykgnbatpmi
//! @title: A closure whose captures are Copy is Copy and Clone
//! @feature: closures
//! @lean(tier): supported
//! @lean(stage): extracted
//! @lean(reason): The `Copy` bound on the closure type is instantiated with aeneas' builtin `Std.core.marker.Copy` where the generic expects the core model's `core.marker.Copy`; the extraction fails to elaborate (`Application type mismatch`); the functions section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): lax-checked
//! @fstar(reason): F* cannot show that a call through a generic `Fn` bound returns the type of the bound (`Subtyping check failed`, expected `u32`, got `f_Output`): the F* library of hax does not relate `FnOnce::Output` to the return type the bound names; the functions section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend rejects the call of a closure or function value (`call of a function value through the Fn traits`); the subset section of the ProVerif input-language page.

pub fn twice<F: Fn(u32) -> u32 + Copy>(f: F) -> u32 {
    let g = f;
    let h = f.clone();
    g(1) + h(2)
}

#[hax_test::equiv]
pub fn copied_closure_calls() -> bool {
    let k = 10;
    twice(|x| x + k) == 23
}
