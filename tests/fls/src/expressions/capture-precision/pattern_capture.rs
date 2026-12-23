//! @fls: fls_7EXHdE2eOVek, fls_iLH8X2U4ADHb
//! @title: Closures matching a single-variant enum and a range pattern
//! @feature: closures
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a range pattern (`pat Range`); the control flow section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine rejects a range pattern (`pat Range`), and a closure is outside the ProVerif subset; the subset section of the ProVerif input-language page.

pub enum Wrapper {
    Only(u32),
}

pub fn single_variant(w: Wrapper) -> u32 {
    let unwrap = || {
        let Wrapper::Only(v) = w;
        v
    };
    unwrap()
}

pub fn in_range(x: u32) -> bool {
    let check = || matches!(x, 1..=5);
    check()
}

#[hax_test::equiv]
pub fn matched_captures() -> bool {
    single_variant(Wrapper::Only(7)) == 7 && in_range(5) && !in_range(6)
}
