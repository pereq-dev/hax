//! @fls: fls_t24iojx7yc23, fls_CSuxTkwR96j9, fls_1941wid94hlg
//! @title: A function item passed to a generic Fn bound and copied
//! @feature: closure-traits
//! @lean(tier): supported
//! @lean(stage): extracted
//! @lean(reason): The `Copy` bound on the function item type is instantiated with aeneas' builtin `Std.core.marker.Copy` where the generic expects the core model's `core.marker.Copy`; the extraction fails to elaborate (`Application type mismatch`); the functions section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): lax-checked
//! @fstar(reason): F* cannot show that a call through a generic `Fn` bound returns the type of the bound (`Subtyping check failed`, expected `u32`, got `f_Output`): the F* library of hax does not relate `FnOnce::Output` to the return type the bound names; the functions section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend rejects a function used as a value (`higher-order reference to a function or constructor`); the subset section of the ProVerif input-language page.

pub fn halve(x: u32) -> u32 {
    x / 2
}

pub fn apply_twice<F: Fn(u32) -> u32 + Copy>(f: F, x: u32) -> u32 {
    let g = f;
    g(f(x))
}

#[hax_test::equiv]
pub fn function_item_through_bound() -> bool {
    apply_twice(halve, 12) == 3
}
