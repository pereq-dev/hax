//! @fls: fls_oFIRXBPXu6Zv
//! @title: Arithmetic overflow observed through wrapping and checked operations
//! @feature: integers
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn wrapping(x: u8) -> u8 {
    x.wrapping_add(250)
}

pub fn checked(x: u8) -> Option<u8> {
    x.checked_add(250)
}

#[hax_test::equiv]
pub fn overflow_behaviour() -> bool {
    wrapping(10) == 4 && checked(10) == None && checked(5) == Some(255)
}
