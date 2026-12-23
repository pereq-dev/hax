//! @fls: fls_5yXuTLQOQ3cc, fls_9r7dopqf1nzl
//! @title: A place expression as the subject of a while let loop
//! @feature: binding-conditionals
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas rejects the `Some(v)` pattern on the indexed place (`Not allowed to expand enumerations with several variants`; aeneas#1253); the control flow section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a `loop`, `while`, or `while let` loop it has no F* encoding for (`Unhandled loop kind`); the control flow section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend rejects the loop (`Loops not supported in ProVerif`); the subset section of the ProVerif input-language page.

pub fn sum_until_none(queue: &[Option<u32>; 3]) -> u32 {
    let mut total = 0;
    let mut i = 0;
    while let Some(v) = queue[i] {
        total += v;
        i += 1;
    }
    total
}

#[hax_test::equiv]
pub fn place_subject_is_read() -> bool {
    sum_until_none(&[Some(1), Some(2), None]) == 3
}
