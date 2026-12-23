//! @fls: fls_vnwbs0exbwcn
//! @title: Ordering of char values by their scalar value
//! @feature: char
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas rejects the ordering operators on `char` (`Invalid inputs for binop`); the types section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): extracted
//! @fstar(reason): F* finds no instance of `Bundle.t_PartialOrdDefaults char char` in the F* library of hax (`Could not solve typeclass constraint`); the types section of the input-language reference.

pub fn is_upper_ascii(c: char) -> bool {
    c >= 'A' && c <= 'Z'
}

#[hax_test::equiv]
pub fn ordered_by_code_point() -> bool {
    is_upper_ascii('Q') && !is_upper_ascii('q') && 'a' < 'b'
}
