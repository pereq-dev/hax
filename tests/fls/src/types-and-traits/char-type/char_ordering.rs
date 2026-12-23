//! @fls: fls_vnwbs0exbwcn
//! @title: Ordering of char values by their scalar value
//! @feature: char
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas rejects the ordering operators on `char` (`Invalid inputs for binop`); the types section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): extracted
//! @fstar(reason): F* finds no instance of `Bundle.t_PartialOrdDefaults char char` in the F* library of hax (`Could not solve typeclass constraint`); the types section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn is_upper_ascii(c: char) -> bool {
    c >= 'A' && c <= 'Z'
}

#[hax_test::equiv]
pub fn ordered_by_code_point() -> bool {
    is_upper_ascii('Q') && !is_upper_ascii('q') && 'a' < 'b'
}
