//! @fls: fls_ltioqbhl14g0, fls_eb00s8fxlvjb, fls_qk5trk8wkvxb, fls_pcromhosmnf0
//! @title: Casts from char to an integer and from u8 to char
//! @feature: casts
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas rejects the casts between `char` and integers (`Unreachable`; aeneas#1251); the arithmetic section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): extracted
//! @fstar(reason): F* finds no instance of `cast_tc char u32` in the F* library of hax (`Could not solve typeclass constraint`); the arithmetic section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn code_point(c: char) -> u32 {
    c as u32
}

pub fn from_byte(b: u8) -> char {
    b as char
}

#[hax_test::equiv]
pub fn char_conversions() -> bool {
    code_point('A') == 65 && from_byte(66) == 'B' && ('a' as u8) == 97
}
