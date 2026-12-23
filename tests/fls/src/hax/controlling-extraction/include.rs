//! @fls: hax_include
//! @title: An item selected for extraction with include
//! @feature: include
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[hax_lib::include]
#[hax_lib::requires(x <= u32::MAX / 3)]
pub fn included(x: u32) -> u32 {
    x * 3
}

#[hax_test::equiv]
pub fn included_item() -> bool {
    included(2) == 6
}
