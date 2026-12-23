//! @fls: fls_doi4z6u55bi7
//! @title: Read and write of a mutable static
//! @feature: mutable-statics
//! @lean(tier): unsupported
//! @lean(stage): aeneas-rejected
//! @lean(reason): The input-language reference places mutable global state outside the value model.
//! @fstar(tier): unsupported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a `static mut` (`Mutable static items are not supported`); the outside-the-value-model section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine rejects a `static mut` (`Mutable static items are not supported`); the outside-the-value-model section of the input-language reference.

pub static mut COUNTER: u32 = 0;

pub fn bump() -> u32 {
    unsafe {
        COUNTER += 1;
        COUNTER
    }
}

#[hax_test::equiv]
pub fn bump_twice() -> bool {
    bump();
    bump() >= 2
}
