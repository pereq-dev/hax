//! @fls: fls_a0u9nnaf6drz, fls_9stc6nul6vq9, fls_pf1v89h7pjhh, fls_h6b1fuw4nvi1
//! @title: Source code removed by conditional compilation
//! @feature: attributes-transparent
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[cfg(any())]
pub fn value() -> u32 {
    1
}

#[cfg(all())]
pub fn value() -> u32 {
    2
}

#[cfg_attr(any(), deprecated)]
pub fn plain() -> u32 {
    3
}

#[hax_test::equiv]
pub fn compiled_items() -> bool {
    value() + plain() == 5
}
