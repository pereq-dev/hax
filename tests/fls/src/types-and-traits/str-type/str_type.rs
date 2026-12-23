//! @fls: fls_wlnoq1qoq2kr, fls_1xa6fas6laha, fls_emcNJzl2tHSA
//! @title: A str slice, its byte length, and its equality
//! @feature: str
//! @lean(tier): supported
//! @lean(stage): extracted
//! @lean(reason): The Lean core model has neither `str::len` nor `PartialEq for str` (`Unknown identifier core.str.Str.len`, `core.Str.Insts.CoreCmpPartialEqStr.eq`); the library-surface section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): typechecked
//! @fstar(reason): the guard does not reduce under `assert_norm` (`Assertion failed`): the core model of `str::len` has no body to unfold; the library-surface section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn byte_len(s: &str) -> usize {
    s.len()
}

#[hax_test::equiv]
pub fn ascii_length() -> bool {
    byte_len("hello") == 5 && byte_len("") == 0
}

#[hax_test::equiv]
pub fn str_equality() -> bool {
    let s: &str = "ab";
    s == "ab" && s != "ba"
}
