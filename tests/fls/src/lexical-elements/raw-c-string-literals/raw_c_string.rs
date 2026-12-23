//! @fls: fls_s76un78zyd0j, fls_VKCW830CzhhN, fls_gLrei65i8Uzq, fls_9nJHsg9dCi66
//! @title: A raw C string literal that keeps backslashes and quotes
//! @feature: literals
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas rejects the C string literals (`Found unexpected constant`); the types section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): extracted
//! @fstar(reason): the F* library of hax has no module `Core_models.Ffi.C_str` (`Module name Core_models.Ffi.C_str could not be resolved`); the types section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

use core::ffi::CStr;

pub fn unescaped() -> &'static CStr {
    cr#"a\n""#
}

#[hax_test::equiv]
pub fn raw_c_string_bytes() -> bool {
    *unescaped().to_bytes_with_nul() == [97, 92, 110, 34, 0]
}
