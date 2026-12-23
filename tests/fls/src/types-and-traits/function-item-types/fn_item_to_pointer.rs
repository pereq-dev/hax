//! @fls: fls_e9x4f7qxvvjv, fls_t24iojx7yc23
//! @title: A function item coerced to a function pointer
//! @feature: function-pointers
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas rejects the function pointer type (`Arrow types are not supported yet`) and the coercion to it (`Invalid input for unop: cast`); the functions section of the input-language reference.
//! @fstar(tier): supported
//! @proverif(tier): unsupported
//! @proverif(reason): the ProVerif backend accepts a function used as a value, which is outside the ProVerif subset, and ProVerif proves the guard; the acceptance is under triage; the subset section of the ProVerif input-language page.

pub fn decrement(x: u32) -> u32 {
    if x > 0 { x - 1 } else { 0 }
}

pub fn apply(f: fn(u32) -> u32, x: u32) -> u32 {
    f(x)
}

#[hax_test::equiv]
pub fn function_item_as_pointer() -> bool {
    let f: fn(u32) -> u32 = decrement;
    apply(f, 2) == 1 && apply(decrement, 3) == 2
}
