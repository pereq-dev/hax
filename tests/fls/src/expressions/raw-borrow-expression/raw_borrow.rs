//! @fls: fls_4e7EE4a8Yvmy, fls_DJxQDBsO9hc7, fls_Ki4FOzJMqtvJ, fls_TS6DvMon5h27, fls_Twkre8IzUa8S, fls_UtjWrE2qeplQ, fls_WlXB0AHifCdd, fls_dTABiwAPGhdZ, fls_gOXUWePymgGV, fls_qQrV8QuGGcVO
//! @title: Immutable and mutable raw borrow expressions
//! @feature: raw-pointers
//! @lean(tier): unsupported
//! @lean(stage): aeneas-rejected
//! @lean(reason): The value-model boundary of the input-language reference: the `&raw` borrow produces a raw pointer, and there are no addresses in the value model.
//! @fstar(tier): unsupported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects the raw pointer (`a node of kind [Raw_pointer] have been found`); the outside-the-value-model section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine rejects the raw pointer (`a node of kind [Raw_pointer] have been found`); the outside-the-value-model section of the input-language reference.

pub fn through_raw(x: &mut u32) -> u32 {
    let p = &raw mut *x;
    let q = &raw const *x;
    unsafe {
        *p = 5;
        *q
    }
}

#[hax_test::equiv]
pub fn raw_round_trip() -> bool {
    let mut x = 1;
    through_raw(&mut x) == 5
}
