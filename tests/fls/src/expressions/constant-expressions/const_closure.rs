//! @fls: fls_8nyu6phm1nji
//! @title: A closure without captures in a constant expression
//! @feature: constants
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas rejects the function pointer type of the constant (`Arrow types are not supported yet`) and the coercion of the closure to it (`Invalid input for unop: cast`); the functions section of the input-language reference.
//! @fstar(tier): supported
//! @proverif(tier): unsupported
//! @proverif(stage): parsed
//! @proverif(reason): a closure is outside the ProVerif subset; the backend extracts it, and ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`); the subset section of the ProVerif input-language page.

pub const ADD_ONE: fn(u8) -> u32 = |x| x as u32 + 1;

#[hax_test::equiv]
pub fn closure_constant_evaluates() -> bool {
    ADD_ONE(1) == 2
}
