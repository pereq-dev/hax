//! @fls: fls_HMJUXHrvOmPl
//! @title: A closure matching a captured slice against slice patterns
//! @feature: closures, slice-patterns
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas rejects the read of the length of the captured slice for the slice pattern (`Unsupported operation: &raw const ... with_metadata`); the control flow section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a slice pattern (`pat Slice`); the control flow section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine rejects a slice pattern (`pat Slice`), and a closure is outside the ProVerif subset; the subset section of the ProVerif input-language page.

pub fn slice_head(xs: &[u32]) -> u32 {
    let head = || match xs {
        [first, ..] => *first,
        [] => 0,
    };
    head()
}

#[hax_test::equiv]
pub fn matched_slice() -> bool {
    slice_head(&[4, 5]) == 4 && slice_head(&[]) == 0
}
