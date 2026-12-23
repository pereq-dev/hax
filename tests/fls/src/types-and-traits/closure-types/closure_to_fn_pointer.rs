//! @fls: fls_3jeootwe6ucu, fls_bsykgnbatpmi
//! @title: A non-capturing closure coerced to a function pointer
//! @feature: function-pointers, coercions
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas rejects the function pointer type (`Arrow types are not supported yet`) and the coercion to it (`Invalid input for unop: cast`); the functions section of the input-language reference.
//! @fstar(tier): supported

pub fn apply(f: fn(u32) -> u32, x: u32) -> u32 {
    f(x)
}

#[hax_test::equiv]
pub fn closure_as_fn_pointer() -> bool {
    apply(|x| x / 3, 12) == 4
}
